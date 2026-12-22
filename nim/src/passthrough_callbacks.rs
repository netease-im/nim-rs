//! 透传服务的事件回调。

use crate::{ProxyNotify, RefHandler};

/// 服务事件。数据由事件持有，可在接收后跨线程使用。
///
/// ```
/// use nim::PassthroughEvent;
/// fn matches_event(event: &PassthroughEvent) -> bool {
///     matches!(event, PassthroughEvent::ProxyNotify(..))
/// }
/// ```
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum PassthroughEvent {
    /// 收到透传通知。
    ProxyNotify(ProxyNotify),
}

#[derive(Default)]
pub(crate) struct PassthroughListener {
    pub(crate) on_proxy_notify: Option<RefHandler<ProxyNotify>>,
}

impl PassthroughListener {
    pub(crate) fn events(tx: crate::event_stream::EventSender<PassthroughEvent>) -> Self {
        Self {
            on_proxy_notify: forward!(tx, |value| PassthroughEvent::ProxyNotify(value.clone())),
        }
    }
}
