use crate::*;
use futures_core::Stream;
use futures_util::StreamExt;
use std::pin::Pin;
use std::task::{ready, Context, Poll};

pub(crate) fn response_channel(id: &str, streaming: bool) -> (AIListener, EventStream<AIEvent>) {
    let (sender, events) = event_stream::channel();
    let listener = AIListener {
        request_id: Some(id.to_owned()),
        streaming,
        sender,
    };
    (listener, events)
}

pub(crate) async fn send(
    request_id: Option<&str>,
    submit: impl FnOnce(request::Failure, *mut c_void),
) -> Result<()> {
    request::send(|failure, data| {
        // Check membership under the same lifecycle lock as the native call.
        // A detached callback may still own a sender after uninit.
        if let Some(id) = request_id {
            if !ai_service::LISTENERS
                .contains(|listener| listener.request_id.as_deref() == Some(id))
            {
                // No native call took ownership of this pending request.
                return unsafe { request::complete::<()>(data, || Err(cancelled())) };
            }
        }
        submit(failure, data);
    })
    .await
}

pub(crate) async fn stop(
    params: &AIModelStreamCallStopParams,
    require_listener: bool,
) -> Result<()> {
    send(
        require_listener.then_some(params.request_id.as_str()),
        |failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_ai_service_stop_ai_model_stream_call(
                &params.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        },
    )
    .await
}

fn cancelled() -> Error {
    Error::new(
        ErrorCode::Cancelled,
        "AI response channel closed before completion",
    )
}

fn response_error(code: u32) -> Error {
    Error {
        code,
        desc: "AI model request failed".into(),
        ..Default::default()
    }
}

fn check_reply(reply: &AIModelCallResult) -> Result<()> {
    if reply.code != ErrorCode::Success as u32 {
        return Err(response_error(reply.code));
    }
    if reply.ai_stream_status == AIModelStreamCallStatus::Aborted {
        return Err(Error::new(
            ErrorCode::RequestFailed,
            "AI stream aborted by server",
        ));
    }
    Ok(())
}

pub(crate) async fn final_response(mut events: EventStream<AIEvent>) -> Result<AIModelCallResult> {
    match events.next().await.ok_or_else(cancelled)?? {
        AIEvent::ProxyAIModelCall(reply) => {
            check_reply(&reply)?;
            Ok(reply)
        }
        AIEvent::ProxyAIModelStreamCall(_) => {
            Err(Error::new(ErrorCode::Internal, "unexpected AI chunk"))
        }
    }
}

/// 单次 AI 请求的流式回复。按到达顺序返回分片，收到最终回复后结束，可通过
/// [`Self::final_result`] 查询完整回复。服务端中止、响应错误、SDK 关闭或队列溢出
/// 会返回一次错误并终止。应用可按需给等待设置超时。
///
/// 丢弃流只会停止本地接收。需要请求服务端停止生成时，请调用 [`Self::stop`]。
///
/// ```no_run
/// use futures_util::StreamExt;
///
/// async fn read(mut stream: nim::AIResponseStream) -> nim::Result<()> {
///     while let Some(chunk) = stream.next().await {
///         println!("{:?}", chunk?.content);
///     }
///     Ok(())
/// }
/// ```
#[derive(Debug)]
#[must_use = "dropping the stream stops receiving AI responses"]
pub struct AIResponseStream {
    stop: AIModelStreamCallStopParams,
    // Keep the request registered for stop() while draining a lagged queue.
    events: Option<(EventStream<AIEvent>, Subscription)>,
    reply: Option<AIModelCallResult>,
}

impl AIResponseStream {
    pub(crate) fn new(
        stop: AIModelStreamCallStopParams,
        events: (EventStream<AIEvent>, Subscription),
    ) -> Self {
        Self {
            stop,
            events: Some(events),
            reply: None,
        }
    }

    /// 返回本次请求的唯一标识，首个分片到达前即可使用。
    ///
    /// ```no_run
    /// fn identify(stream: &nim::AIResponseStream) -> &str {
    ///     stream.request_id()
    /// }
    /// ```
    pub fn request_id(&self) -> &str {
        &self.stop.request_id
    }

    /// 流读到终态回复后可查询完整结果。未收到终态回复或本地提前停止时返回 `None`。
    ///
    /// ```no_run
    /// fn result(stream: &nim::AIResponseStream) -> Option<&nim::AIModelCallResult> {
    ///     stream.final_result()
    /// }
    /// ```
    pub fn final_result(&self) -> Option<&AIModelCallResult> {
        self.reply.as_ref()
    }

    /// 请求服务端停止本次输出。确认成功后结束本地接收并丢弃缓冲区。
    /// 已结束时直接成功。客户端重新初始化后返回取消错误，不会向新客户端提交请求。
    /// 停止请求失败时返回原生错误，仍可继续读取。
    ///
    /// ```no_run
    /// async fn cancel(stream: &mut nim::AIResponseStream) -> nim::Result<()> {
    ///     stream.stop().await
    /// }
    /// ```
    pub async fn stop(&mut self) -> Result<()> {
        if self.events.is_some() {
            stop(&self.stop, true).await?;
            self.events = None;
        }
        Ok(())
    }
}

impl Stream for AIResponseStream {
    type Item = Result<AIModelStreamCallResult>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let Some((events, _)) = self.events.as_mut() else {
            return Poll::Ready(None);
        };
        let error = match ready!(Pin::new(events).poll_next(cx)) {
            Some(Ok(AIEvent::ProxyAIModelStreamCall(chunk))) => {
                if chunk.code == 0 || chunk.code == ErrorCode::Success as i32 {
                    return Poll::Ready(Some(Ok(chunk)));
                }
                Some(response_error(chunk.code as u32))
            }
            Some(Ok(AIEvent::ProxyAIModelCall(reply))) => {
                let error = check_reply(&reply).err();
                self.reply = Some(reply);
                error
            }
            Some(Err(error)) => Some(error),
            None => Some(cancelled()),
        };
        self.events = None;
        Poll::Ready(error.map(Err))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures_executor::block_on;
    use futures_util::FutureExt;

    fn reply(listener: &AIListener, result: AIModelCallResult) {
        listener.send_with(result.request_id.as_bytes(), || {
            AIEvent::ProxyAIModelCall(result.clone())
        });
    }

    fn send_chunk(listener: &AIListener, result: AIModelStreamCallResult) {
        listener.send_with(result.request_id.as_bytes(), || {
            AIEvent::ProxyAIModelStreamCall(result.clone())
        });
    }

    fn response(id: &str, status: AIModelStreamCallStatus) -> AIModelCallResult {
        AIModelCallResult {
            request_id: id.into(),
            ai_stream_status: status,
            ..Default::default()
        }
    }

    fn chunk(id: &str) -> AIModelStreamCallResult {
        AIModelStreamCallResult {
            request_id: id.into(),
            code: 200,
            ..Default::default()
        }
    }

    fn stream(id: &str) -> (AIListener, AIResponseStream) {
        let (listener, events) = response_channel(id, true);
        let params = AIModelStreamCallStopParams {
            request_id: id.into(),
            account_id: "bot".into(),
        };
        (
            listener,
            AIResponseStream::new(params, (events, Subscription::new(|| {}))),
        )
    }

    #[test]
    fn ordinary_call_ignores_unrelated_replies_and_accepts_an_early_result() {
        let (listener, mut events) = response_channel("a", false);
        assert!(!listener.streaming);
        reply(&listener, response("b", AIModelStreamCallStatus::None));
        assert!(events.next().now_or_never().is_none());
        reply(&listener, response("a", AIModelStreamCallStatus::None));
        let result = block_on(final_response(events)).unwrap();
        assert_eq!(result.request_id, "a");
    }

    #[test]
    fn ordinary_call_reports_cancellation_and_preserves_unknown_error_code() {
        let (listener, events) = response_channel("a", false);
        drop(listener);
        let err = block_on(final_response(events)).unwrap_err();
        assert_eq!(err.code, ErrorCode::Cancelled as u32);

        let (listener, events) = response_channel("a", false);
        reply(
            &listener,
            AIModelCallResult {
                request_id: "a".into(),
                code: 999_999,
                ..Default::default()
            },
        );
        assert_eq!(block_on(final_response(events)).unwrap_err().code, 999_999);
    }

    #[test]
    fn stream_filters_before_enqueue_and_keeps_final_result_separate() {
        let (listener, mut stream) = stream("a");
        assert_eq!(stream.request_id(), "a");
        for _ in 0..4096 {
            send_chunk(&listener, chunk("b"));
        }
        reply(&listener, response("b", AIModelStreamCallStatus::Stopped));
        assert!(stream.next().now_or_never().is_none());
        send_chunk(&listener, chunk("a"));
        reply(&listener, response("a", AIModelStreamCallStatus::Generated));
        send_chunk(&listener, chunk("a"));
        assert_eq!(block_on(stream.next()).unwrap().unwrap().request_id, "a");
        assert!(block_on(stream.next()).is_none());
        assert_eq!(
            stream.final_result().unwrap().ai_stream_status,
            AIModelStreamCallStatus::Generated
        );
        assert!(block_on(stream.next()).is_none());
    }

    #[test]
    fn stopped_stream_ends_and_aborted_stream_emits_one_error() {
        for state in [
            AIModelStreamCallStatus::Stopped,
            AIModelStreamCallStatus::Aborted,
        ] {
            let (listener, mut stream) = stream("a");
            reply(&listener, response("a", state));
            if state == AIModelStreamCallStatus::Aborted {
                let err = block_on(stream.next()).unwrap().unwrap_err();
                assert_eq!(err.code, ErrorCode::RequestFailed as u32);
            }
            assert!(block_on(stream.next()).is_none());
            assert_eq!(stream.final_result().unwrap().ai_stream_status, state);
            block_on(stream.stop()).unwrap();
        }
    }

    #[test]
    fn stream_propagates_chunk_failure_or_shutdown_once() {
        let (listener, mut failed) = stream("a");
        send_chunk(
            &listener,
            AIModelStreamCallResult {
                code: 503,
                ..chunk("a")
            },
        );
        assert_eq!(block_on(failed.next()).unwrap().unwrap_err().code, 503);
        assert!(block_on(failed.next()).is_none());

        let (listener, mut cancelled) = stream("b");
        drop(listener);
        let err = block_on(cancelled.next()).unwrap().unwrap_err();
        assert_eq!(err.code, ErrorCode::Cancelled as u32);
        assert!(block_on(cancelled.next()).is_none());
    }

    #[test]
    fn stream_reports_backpressure_instead_of_truncating_the_reply() {
        let (listener, events) = response_channel("a", true);
        let (tx, rx) = std::sync::mpsc::channel();
        let request = Subscription::new(move || tx.send(()).unwrap());
        let mut stream = AIResponseStream::new(Default::default(), (events, request));
        for _ in 0..4096 {
            send_chunk(&listener, chunk("a"));
        }
        assert_eq!(rx.try_recv(), Err(std::sync::mpsc::TryRecvError::Empty));
        while let Some(item) = block_on(stream.next()) {
            if let Err(error) = item {
                assert_eq!(error.detail["reason"], "event_stream_lagged");
                assert_eq!(rx.try_recv(), Ok(()));
                assert!(block_on(stream.next()).is_none());
                return;
            }
        }
        panic!("missing lag notification");
    }

    #[test]
    fn ai_requests_are_send() {
        fn assert_send<T: Send>(_: T) {}
        let params = ProxyAIModelCallParams::default();
        let (_, mut replies) = stream("a");
        assert_send(AIService.proxy_ai_model_call(&params));
        assert_send(AIService.proxy_ai_model_stream_call(&params));
        assert_send(replies.stop());
    }

    #[test]
    #[ignore = "requires the native NIM SDK on the library search path"]
    fn reinitialization_rejects_stale_submission_and_stream_stop() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("nim-ai-test-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let config = InitOption {
            app_key: "offline-test".into(),
            app_data_path: dir.to_str().unwrap().into(),
            ..Default::default()
        };
        Client::init(config.clone())?;
        let (listener, events) = response_channel("old", true);
        // Simulate a callback that still owns a sender after detachment.
        let _in_flight = listener.sender.clone();
        let events = (events, AIService.subscribe_listener(listener)?);
        let mut stale = AIResponseStream::new(
            AIModelStreamCallStopParams {
                request_id: "old".into(),
                ..Default::default()
            },
            events,
        );
        Client::uninit()?;
        Client::init(config)?;
        let (listener, _events) = response_channel("new", true);
        let _current = AIService.subscribe_listener(listener)?;
        assert!(stale.next().now_or_never().is_none());
        let submit = block_on(send(Some("old"), |_, _| panic!("stale submission")));
        assert_eq!(submit.unwrap_err().code, ErrorCode::Cancelled as u32);
        let stop = block_on(stale.stop()).unwrap_err();
        assert_eq!(stop.code, ErrorCode::Cancelled as u32);
        Client::uninit()?;
        std::fs::remove_dir_all(dir).unwrap();
        Ok(())
    }
}
