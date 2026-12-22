use crate::{Result, Subscription};
use async_channel::{Receiver, Sender};
use futures_core::Stream;
use std::{
    pin::Pin,
    task::{ready, Context, Poll},
};

/// 观察最新状态。首次 `next().await` 读取当前值，后续只交付与上次不同的值。
/// 读取前的多次变化可以合并。原生查询失败时返回一次错误并结束。
/// 客户端关闭后流结束，释放流自动停止观察。
///
/// # 示例
///
/// ```no_run
/// use futures_util::StreamExt;
/// use nim::{LoginStatus, StateStream};
///
/// async fn observe(mut states: StateStream<LoginStatus>) -> nim::Result<()> {
///     while let Some(status) = states.next().await {
///         println!("{:?}", status?);
///     }
///     Ok(())
/// }
/// ```
#[must_use = "dropping the stream stops watching the state"]
pub struct StateStream<T> {
    changes: Pin<Box<Receiver<()>>>,
    snapshot: Box<dyn Fn() -> Result<Option<T>> + Send>,
    last: Option<T>,
    subscription: Option<Subscription>,
}

impl<T: std::fmt::Debug> std::fmt::Debug for StateStream<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StateStream")
            .field("last", &self.last)
            .finish_non_exhaustive()
    }
}

impl<T> StateStream<T> {
    pub(crate) fn watch(
        register: impl FnOnce(Sender<()>) -> Result<Subscription>,
        snapshot: impl Fn() -> Result<Option<T>> + Send + 'static,
    ) -> Result<Self> {
        let (notify, changes) = async_channel::bounded(1);
        // Coalesce changes before the first poll into the initial read.
        notify.try_send(()).ok();
        let subscription = register(notify)?;
        Ok(Self {
            changes: Box::pin(changes),
            snapshot: Box::new(snapshot),
            last: None,
            subscription: Some(subscription),
        })
    }

    /// 查询当前状态，不改变下一次交付的基准。流已结束或客户端关闭时返回 `Ok(None)`。
    /// 原生查询失败时返回错误。持续观察时直接循环调用 `next().await` 即可。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// fn current(service: &nim::LoginService) -> nim::Result<Option<nim::LoginStatus>> {
    ///     service.watch_status()?.current()
    /// }
    /// ```
    pub fn current(&self) -> Result<Option<T>> {
        if self.subscription.is_none() || self.changes.is_closed() {
            return Ok(None);
        }
        (self.snapshot)()
    }
}

impl<T: Copy + Eq + Unpin> Stream for StateStream<T> {
    type Item = Result<T>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        while this.subscription.is_some() {
            if ready!(this.changes.as_mut().poll_next(cx)).is_none() {
                break;
            }
            match this.current() {
                Ok(Some(value)) if this.last == Some(value) => continue,
                Ok(Some(value)) => {
                    this.last = Some(value);
                    return Poll::Ready(Some(Ok(value)));
                }
                Ok(None) => break,
                Err(error) => {
                    this.subscription.take();
                    return Poll::Ready(Some(Err(error)));
                }
            }
        }
        this.subscription.take();
        Poll::Ready(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Error, ErrorCode};
    use futures_util::{FutureExt, StreamExt};
    use std::sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Arc,
    };
    use std::task::{Wake, Waker};

    #[derive(Default)]
    struct Signal(AtomicBool);

    impl Wake for Signal {
        fn wake(self: Arc<Self>) {
            self.0.store(true, Ordering::SeqCst);
        }
    }

    fn watch(
        snapshot: impl Fn() -> Result<Option<usize>> + Send + 'static,
    ) -> (Sender<()>, StateStream<usize>) {
        let mut sender = None;
        let stream = StateStream::watch(
            |notify| {
                sender = Some(notify);
                Ok(Subscription::new(|| {}))
            },
            snapshot,
        )
        .unwrap();
        (sender.unwrap(), stream)
    }

    #[test]
    fn first_poll_reads_latest_and_a_return_to_the_initial_state_is_visible() {
        let state = Arc::new(AtomicUsize::new(1));
        let reader = state.clone();
        let (notify, mut stream) = watch(move || Ok(Some(reader.load(Ordering::SeqCst))));
        state.store(2, Ordering::SeqCst);
        assert!(notify.try_send(()).unwrap_err().is_full());
        assert_eq!(stream.current().unwrap(), Some(2));
        assert!(matches!(stream.next().now_or_never(), Some(Some(Ok(2)))));
        state.store(1, Ordering::SeqCst);
        notify.try_send(()).unwrap();
        assert!(matches!(stream.next().now_or_never(), Some(Some(Ok(1)))));
        assert!(stream.next().now_or_never().is_none());
    }

    #[test]
    fn delayed_callback_cannot_replace_a_newer_snapshot() {
        let (notify, mut stream) = watch(|| Ok(Some(2)));
        assert!(matches!(stream.next().now_or_never(), Some(Some(Ok(2)))));
        notify.try_send(()).unwrap();
        assert!(stream.next().now_or_never().is_none());
        assert_eq!(stream.current().unwrap(), Some(2));
    }

    #[test]
    fn change_during_read_is_delivered_and_shutdown_wakes_the_consumer() {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut sender = None;
        let mut stream = StateStream::watch(
            |notify| {
                tx.send(notify.clone()).unwrap();
                sender = Some(notify);
                Ok(Subscription::new(|| {}))
            },
            move || {
                if let Ok(notify) = rx.try_recv() {
                    notify.try_send(()).unwrap();
                    return Ok(Some(1));
                }
                Ok(Some(2))
            },
        )
        .unwrap();
        assert!(matches!(stream.next().now_or_never(), Some(Some(Ok(1)))));
        assert!(matches!(stream.next().now_or_never(), Some(Some(Ok(2)))));
        let signal = Arc::new(Signal::default());
        let waker = Waker::from(signal.clone());
        let mut cx = Context::from_waker(&waker);
        assert!(Pin::new(&mut stream).poll_next(&mut cx).is_pending());
        drop(sender);
        assert!(signal.0.load(Ordering::SeqCst));
        assert!(matches!(stream.next().now_or_never(), Some(None)));
        assert_eq!(stream.current().unwrap(), None);
    }

    #[test]
    fn detached_registration_ends_even_with_a_callback_in_flight() {
        let (_in_flight, mut stream) = watch(|| Ok(None));
        assert!(matches!(stream.next().now_or_never(), Some(None)));
    }

    #[test]
    fn dropping_stream_and_failed_snapshot_each_release_their_registration() {
        for fail in [false, true] {
            let (tx, rx) = std::sync::mpsc::channel();
            let mut stream = StateStream::<usize>::watch(
                |notify| {
                    Ok(Subscription::new(move || {
                        drop(notify);
                        tx.send(()).unwrap();
                    }))
                },
                || Err(Error::new(ErrorCode::Misuse, "failed")),
            )
            .unwrap();
            if fail {
                let error = stream.next().now_or_never().unwrap().unwrap().unwrap_err();
                assert_eq!(error.code, ErrorCode::Misuse as u32);
                assert!(matches!(stream.next().now_or_never(), Some(None)));
                rx.try_recv().unwrap();
            }
            drop(stream);
            if !fail {
                rx.try_recv().unwrap();
            }
        }
    }
}
