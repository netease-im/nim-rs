use crate::*;
type NotificationOnReceiveCustomNotificationsHandler =
    Box<dyn Fn(&[CustomNotification]) + Send + Sync>;
type NotificationOnReceiveBroadcastNotificationsHandler =
    Box<dyn Fn(&[BroadcastNotification]) + Send + Sync>;
/// 服务事件。数据由事件持有，可在接收后跨线程使用。
///
/// ```
/// use nim::NotificationEvent;
/// fn matches_event(event: &NotificationEvent) -> bool {
///     matches!(event, NotificationEvent::ReceiveCustomNotifications(..))
/// }
/// ```
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum NotificationEvent {
    /// 收到自定义通知。
    ReceiveCustomNotifications(Vec<CustomNotification>),
    /// 收到广播通知。
    ReceiveBroadcastNotifications(Vec<BroadcastNotification>),
}

#[derive(Default)]
pub(crate) struct NotificationListener {
    pub(crate) on_receive_custom_notifications:
        Option<NotificationOnReceiveCustomNotificationsHandler>,
    pub(crate) on_receive_broadcast_notifications:
        Option<NotificationOnReceiveBroadcastNotificationsHandler>,
}

impl NotificationListener {
    pub(crate) fn events(tx: crate::event_stream::EventSender<NotificationEvent>) -> Self {
        Self {
            on_receive_custom_notifications: forward!(tx, |value| {
                NotificationEvent::ReceiveCustomNotifications(value.to_vec())
            }),
            on_receive_broadcast_notifications: forward!(tx, |value| {
                NotificationEvent::ReceiveBroadcastNotifications(value.to_vec())
            }),
        }
    }
}
