//! 用户状态订阅事件。
use crate::UserStatus;

type StatusHandler = Box<dyn Fn(&[UserStatus]) + Send + Sync>;

/// 服务事件。数据由事件持有，可在接收后跨线程使用。
///
/// ```
/// use nim::SubscribeEvent;
/// fn matches_event(event: &SubscribeEvent) -> bool {
///     matches!(event, SubscribeEvent::UserStatusChanged(..))
/// }
/// ```
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum SubscribeEvent {
    /// 按批接收变更，应用被终止但厂商推送仍可达时，默认可能不触发连接断开事件。
    UserStatusChanged(Vec<UserStatus>),
}

#[derive(Default)]
pub(crate) struct SubscribeListener {
    pub(crate) on_user_status_changed: Option<StatusHandler>,
}

impl SubscribeListener {
    pub(crate) fn events(tx: crate::event_stream::EventSender<SubscribeEvent>) -> Self {
        Self {
            on_user_status_changed: forward!(tx, |value| SubscribeEvent::UserStatusChanged(
                value.to_vec()
            )),
        }
    }
}
