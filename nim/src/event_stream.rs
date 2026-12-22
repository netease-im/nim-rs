use crate::{Error, ErrorCode, Result, Subscription};
use async_channel::{Receiver, Sender, TrySendError};
use futures_core::Stream;
use std::pin::Pin;
use std::sync::{Arc, Mutex, Weak};
use std::task::{Context, Poll};

const CAPACITY: usize = 256;

// Only registration, overflow and completion touch this lock. A weak sender
// reference lets dropping the stream remove the listener immediately.
#[derive(Debug, Default)]
struct State {
    lagged: bool,
    subscription: Option<Subscription>,
}

/// 独立的本地事件订阅。通过 [`Stream`] 依次读取已拥有的数据，丢弃流即退订。
/// 退订不改变服务端订阅、过滤器或其他流。原生监听释放后，读完队列即返回 `None`。
///
/// 每个流最多缓存 256 个事件（一个批次算一个事件）。SDK 线程不会等待消费。
/// 队列溢出时立即退订，读完已入队事件后返回一次 [`ErrorCode::Cancelled`]，
/// `detail["reason"]` 为 `event_stream_lagged`，随后结束。请重新订阅并同步遗漏的数据。
///
/// ```no_run
/// use futures_util::StreamExt;
/// use nim::{EventStream, MessageEvent, Result};
///
/// async fn read(mut events: EventStream<MessageEvent>) -> Result<()> {
///     while let Some(event) = events.next().await {
///         if let MessageEvent::ReceiveMessages(batch) = event? {
///             println!("{}", batch.len());
///         }
///     }
///     Ok(())
/// }
/// ```
#[derive(Debug)]
#[must_use = "dropping the stream immediately unsubscribes"]
pub struct EventStream<T> {
    receiver: Pin<Box<Receiver<T>>>,
    state: Arc<Mutex<State>>,
}

impl<T> EventStream<T> {
    pub(crate) fn attach(self, subscription: Subscription) -> Self {
        // The listener can already have filled the queue during registration.
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if !state.lagged {
            state.subscription = Some(subscription);
        }
        drop(state);
        self
    }
}

impl<T> Stream for EventStream<T> {
    type Item = Result<T>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        match self.receiver.as_mut().poll_next(cx) {
            Poll::Ready(None) => {
                let state =
                    std::mem::take(&mut *self.state.lock().unwrap_or_else(|e| e.into_inner()));
                if state.lagged {
                    let mut error =
                        Error::new(ErrorCode::Cancelled, "event stream capacity exceeded");
                    error
                        .detail
                        .insert("reason".into(), "event_stream_lagged".into());
                    return Poll::Ready(Some(Err(error)));
                }
                Poll::Ready(None)
            }
            next => next.map(|event| event.map(Ok)),
        }
    }
}

#[derive(Clone)]
pub(crate) struct EventSender<T> {
    sender: Sender<T>,
    state: Weak<Mutex<State>>,
}

impl<T> EventSender<T> {
    pub(crate) fn is_closed(&self) -> bool {
        self.sender.is_closed()
    }

    pub(crate) fn send_with(&self, build: impl FnOnce() -> T) {
        if self.is_closed() {
            return;
        }
        // Avoid cloning a full batch when there is no space. A concurrent
        // producer may still fill the last slot while the payload is built.
        if self.sender.is_full()
            || matches!(self.sender.try_send(build()), Err(TrySendError::Full(_)))
        {
            self.overflow();
        }
    }

    fn overflow(&self) {
        let Some(state) = self.state.upgrade() else {
            return;
        };
        let subscription = {
            let mut state = state.lock().unwrap_or_else(|e| e.into_inner());
            if self.sender.is_closed() || state.lagged {
                return;
            }
            state.lagged = true;
            state.subscription.take()
        };
        self.sender.close();
        drop(subscription);
    }
}

pub(crate) fn channel<T>() -> (EventSender<T>, EventStream<T>) {
    let (sender, receiver) = async_channel::bounded(CAPACITY);
    let state = Arc::new(Mutex::new(State::default()));
    (
        EventSender {
            sender,
            state: Arc::downgrade(&state),
        },
        EventStream {
            receiver: Box::pin(receiver),
            state,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures_executor::block_on;
    use futures_util::{FutureExt, StreamExt};
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn overflow_detaches_before_drain_and_skips_late_payloads() {
        let (tx, queue) = channel::<usize>();
        let released = Arc::new(AtomicUsize::new(0));
        let count = released.clone();
        let _queue = queue.attach(Subscription::new(move || {
            count.fetch_add(1, Ordering::Relaxed);
        }));
        let built = Arc::new(AtomicUsize::new(0));
        let copies = built.clone();
        let notify: Option<Box<dyn Fn()>> = forward!(tx, || copies.fetch_add(1, Ordering::Relaxed));
        let notify = notify.unwrap();
        for _ in 0..CAPACITY {
            notify();
        }
        assert_eq!(released.load(Ordering::Relaxed), 0);
        notify();
        assert_eq!(released.load(Ordering::Relaxed), 1);
        notify();
        assert_eq!(built.load(Ordering::Relaxed), CAPACITY);
    }

    #[test]
    fn overflow_during_registration_releases_the_incoming_subscription() {
        let (tx, queue) = channel::<()>();
        let notify: Option<Box<dyn Fn()>> = forward!(tx, || ());
        let notify = notify.unwrap();
        for _ in 0..=CAPACITY {
            notify();
        }
        let (done, released) = std::sync::mpsc::channel();
        let _queue = queue.attach(Subscription::new(move || done.send(()).unwrap()));
        assert_eq!(released.try_recv(), Ok(()));
    }

    #[test]
    fn another_callback_can_fill_the_last_slot_during_conversion() {
        let (tx, mut queue) = channel();
        for id in 0..CAPACITY - 1 {
            tx.send_with(|| id);
        }
        tx.send_with(|| {
            tx.send_with(|| CAPACITY - 1);
            CAPACITY
        });
        for id in 0..CAPACITY {
            assert_eq!(block_on(queue.next()).unwrap().unwrap(), id);
        }
        let error = queue.next().now_or_never().unwrap().unwrap().unwrap_err();
        assert_eq!(error.detail["reason"], "event_stream_lagged");
    }

    #[test]
    fn slow_reader_drains_the_prefix_then_observes_one_terminal_error() {
        let (slow, mut queue) = channel();
        let (fast, mut other) = channel();
        for id in 0..CAPACITY + 3 {
            slow.send_with(|| id);
            fast.send_with(|| id);
            assert_eq!(block_on(other.next()).unwrap().unwrap(), id);
        }
        for id in 0..CAPACITY {
            assert_eq!(block_on(queue.next()).unwrap().unwrap(), id);
        }
        let error = block_on(queue.next()).unwrap().unwrap_err();
        assert_eq!(error.detail["reason"], "event_stream_lagged");
        assert!(block_on(queue.next()).is_none());
        assert!(other.next().now_or_never().is_none());
        drop(fast);
        assert!(block_on(other.next()).is_none());
    }

    #[test]
    fn cancellation_releases_subscription_once_and_ignores_late_events() {
        let count = Arc::new(AtomicUsize::new(0));
        let captured = count.clone();
        let (tx, stream) = channel::<()>();
        let stream = stream.attach(Subscription::new(move || {
            captured.fetch_add(1, Ordering::Relaxed);
        }));
        drop(stream);
        tx.send_with(|| panic!("cancelled stream built a payload"));
        assert_eq!(count.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn callbacks_copy_borrowed_data_before_the_sdk_reuses_it() {
        let (tx, mut events) = channel();
        let listener = crate::FriendListener::events(tx);
        let mut account = String::from("first");
        listener.on_friend_deleted.unwrap()(&account, Default::default());
        account.clear();
        assert!(
            matches!(block_on(events.next()), Some(Ok(crate::FriendEvent::FriendDeleted(id, _))) if id == "first")
        );
    }
}
