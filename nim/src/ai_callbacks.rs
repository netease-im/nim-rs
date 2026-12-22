use crate::*;
/// 服务事件。数据由事件持有，可在接收后跨线程使用。
///
/// ```
/// use nim::AIEvent;
/// fn matches_event(event: &AIEvent) -> bool {
///     matches!(event, AIEvent::ProxyAIModelCall(..))
/// }
/// ```
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum AIEvent {
    /// AI 消息的响应
    ProxyAIModelCall(AIModelCallResult),
    /// AI 消息的流式响应 SDK 10.8.30
    ProxyAIModelStreamCall(AIModelStreamCallResult),
}

pub(crate) struct AIListener {
    pub(crate) request_id: Option<String>,
    pub(crate) streaming: bool,
    pub(crate) sender: event_stream::EventSender<AIEvent>,
}

impl AIListener {
    pub(crate) fn events(sender: event_stream::EventSender<AIEvent>) -> Self {
        Self {
            request_id: None,
            streaming: true,
            sender,
        }
    }

    // Match the borrowed request ID before copying any strings or attachments.
    pub(crate) fn send_with(&self, id: &[u8], build: impl FnOnce() -> AIEvent) {
        if self
            .request_id
            .as_ref()
            .is_none_or(|key| key.as_bytes() == id)
        {
            self.sender.send_with(build);
        }
    }
}
