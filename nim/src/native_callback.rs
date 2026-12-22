use crate::*;
use std::ptr::NonNull;
use std::sync::{mpsc, Arc, Weak};

pub(crate) struct Handle<H> {
    raw: NonNull<H>,
    release: unsafe extern "C" fn(*mut H),
}

// Each handle uniquely owns a native listener or parser copy that can be released on any thread.
unsafe impl<H> Send for Handle<H> {}

impl<H> Drop for Handle<H> {
    fn drop(&mut self) {
        unsafe { (self.release)(self.raw.as_ptr()) }
    }
}

impl<H> Handle<H> {
    pub(crate) unsafe fn new(raw: *mut H, release: unsafe extern "C" fn(*mut H)) -> Result<Self> {
        Ok(Self {
            raw: NonNull::new(raw)
                .ok_or_else(|| Error::new(ErrorCode::Internal, "missing callback handle"))?,
            release,
        })
    }

    pub(crate) fn as_ptr(&self) -> *const H {
        self.raw.as_ptr()
    }
}

type Cleanup = Box<dyn FnOnce() + Send>;

// Share one worker while native guards exist. The last sender closes the queue.
pub(crate) fn cleanup_sender() -> Result<Arc<mpsc::Sender<Cleanup>>> {
    static SENDER: Mutex<Weak<mpsc::Sender<Cleanup>>> = Mutex::new(Weak::new());
    let mut shared = SENDER.lock().unwrap();
    if let Some(sender) = shared.upgrade() {
        return Ok(sender);
    }
    let (tx, rx) = mpsc::channel::<Cleanup>();
    std::thread::Builder::new()
        .name("nim-cleanup".into())
        .spawn(move || {
            for cleanup in rx {
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(cleanup));
            }
        })
        .map_err(|error| Error::new(ErrorCode::Internal, &error.to_string()))?;
    let sender = Arc::new(tx);
    *shared = Arc::downgrade(&sender);
    Ok(sender)
}

pub(crate) fn run_cleanup(sender: &mpsc::Sender<Cleanup>, cleanup: impl FnOnce() + Send + 'static) {
    if IN_CALLBACK.get() {
        // Native dispatch may hold the listener lock or wait for the caller.
        sender
            .send(Box::new(cleanup))
            .expect("cleanup worker stopped");
    } else {
        cleanup();
    }
}

// One slot per native context. In-flight callbacks retain their own snapshot.
type Slot<T> = Mutex<Option<Arc<T>>>;

pub(crate) fn attach<T: Send + Sync + 'static, F: FnOnce() + Send + 'static>(
    value: T,
    install: impl FnOnce(*mut c_void) -> Result<F>,
) -> Result<impl FnOnce() + Send + 'static> {
    let sender = cleanup_sender()?;
    let slot = Arc::new(Mutex::new(Some(Arc::new(value))));
    let weak = Arc::downgrade(&slot);
    // The bridge consumes this reference even when registration fails.
    let cleanup = install(Arc::into_raw(slot).cast_mut().cast())?;
    Ok(move || {
        let Some(slot) = weak.upgrade() else { return };
        let captured = slot.lock().unwrap().take();
        run_cleanup(&sender, cleanup);
        drop(captured);
    })
}

// The bridge retains the context for the query. Dispatch takes its own snapshot after conversion.
pub(crate) unsafe fn interested<T>(
    context: *const c_void,
    accepts: impl FnOnce(&T) -> bool,
) -> bool {
    (*context.cast::<Slot<T>>())
        .lock()
        .unwrap()
        .as_deref()
        .is_some_and(accepts)
}

pub(crate) unsafe fn dispatch<T>(context: *const c_void, invoke: impl FnOnce(&T)) {
    callback(|| {
        let snapshot = (*context.cast::<Slot<T>>()).lock().unwrap().clone();
        if let Some(value) = snapshot {
            invoke(&value);
        }
    });
}

pub(crate) unsafe fn release<T>(context: *mut c_void) {
    callback(|| drop(Arc::from_raw(context.cast::<Slot<T>>())));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_unsubscribe_uses_one_worker_outside_the_callback() {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut contexts = Vec::new();
        let mut subscriptions = Vec::new();
        for _ in 0..8 {
            let tx = tx.clone();
            let cleanup = attach((), |context| {
                contexts.push(context);
                Ok(move || {
                    tx.send(std::thread::current().id()).unwrap();
                })
            })
            .unwrap();
            subscriptions.push(Subscription::new(cleanup));
        }
        callback(move || drop(subscriptions));
        for context in contexts {
            unsafe { release::<()>(context) };
        }
        let worker = rx.recv_timeout(std::time::Duration::from_secs(3)).unwrap();
        assert_ne!(worker, std::thread::current().id());
        for _ in 1..8 {
            assert_eq!(
                rx.recv_timeout(std::time::Duration::from_secs(3)).unwrap(),
                worker
            );
        }
    }
}
