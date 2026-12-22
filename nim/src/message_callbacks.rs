use crate::*;
type MessageOnReceiveMessagesHandler = Box<dyn Fn(&[Message]) + Send + Sync>;
type MessageOnReceiveP2PMessageReadReceiptsHandler =
    Box<dyn Fn(&[P2PMessageReadReceipt]) + Send + Sync>;
type MessageOnReceiveTeamMessageReadReceiptsHandler =
    Box<dyn Fn(&[TeamMessageReadReceipt]) + Send + Sync>;
type MessageOnMessageRevokeNotificationsHandler =
    Box<dyn Fn(&[MessageRevokeNotification]) + Send + Sync>;
type MessageOnMessageDeletedNotificationsHandler =
    Box<dyn Fn(&[MessageDeletedNotification]) + Send + Sync>;
type MessageOnClearHistoryNotificationsHandler =
    Box<dyn Fn(&[ClearHistoryNotification]) + Send + Sync>;
type MessageOnReceiveMessagesModifiedHandler = Box<dyn Fn(&[Message]) + Send + Sync>;
/// 服务事件。数据由事件持有，可在接收后跨线程使用。
///
/// ```
/// use nim::MessageEvent;
/// fn matches_event(event: &MessageEvent) -> bool {
///     matches!(event, MessageEvent::ReceiveMessages(..))
/// }
/// ```
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum MessageEvent {
    /// 收到一批新消息
    ReceiveMessages(Vec<Message>),
    /// 点对点已读回执
    ReceiveP2PMessageReadReceipts(Vec<P2PMessageReadReceipt>),
    /// 群已读回执
    ReceiveTeamMessageReadReceipts(Vec<TeamMessageReadReceipt>),
    /// 消息撤回
    MessageRevokeNotifications(Vec<MessageRevokeNotification>),
    /// 消息 pin 状态
    MessagePinNotification(MessagePinNotification),
    /// 消息快捷评论
    MessageQuickCommentNotification(MessageQuickCommentNotification),
    /// 消息被删除
    MessageDeletedNotifications(Vec<MessageDeletedNotification>),
    /// 清空会话历史消息
    ClearHistoryNotifications(Vec<ClearHistoryNotification>),
    /// 本端发送消息状态
    SendMessage(Box<Message>),
    /// 更新消息在线同步通知
    ReceiveMessagesModified(Vec<Message>),
}

#[derive(Default)]
pub(crate) struct MessageListener {
    pub(crate) on_receive_messages: Option<MessageOnReceiveMessagesHandler>,
    pub(crate) on_receive_p2p_message_read_receipts:
        Option<MessageOnReceiveP2PMessageReadReceiptsHandler>,
    pub(crate) on_receive_team_message_read_receipts:
        Option<MessageOnReceiveTeamMessageReadReceiptsHandler>,
    pub(crate) on_message_revoke_notifications: Option<MessageOnMessageRevokeNotificationsHandler>,
    pub(crate) on_message_pin_notification: Option<RefHandler<MessagePinNotification>>,
    pub(crate) on_message_quick_comment_notification:
        Option<RefHandler<MessageQuickCommentNotification>>,
    pub(crate) on_message_deleted_notifications:
        Option<MessageOnMessageDeletedNotificationsHandler>,
    pub(crate) on_clear_history_notifications: Option<MessageOnClearHistoryNotificationsHandler>,
    pub(crate) on_send_message: Option<RefHandler<Message>>,
    pub(crate) on_receive_messages_modified: Option<MessageOnReceiveMessagesModifiedHandler>,
}

impl MessageListener {
    pub(crate) fn events(tx: crate::event_stream::EventSender<MessageEvent>) -> Self {
        Self {
            on_receive_messages: forward!(tx, |value| MessageEvent::ReceiveMessages(
                value.to_vec()
            )),
            on_receive_p2p_message_read_receipts: forward!(tx, |value| {
                MessageEvent::ReceiveP2PMessageReadReceipts(value.to_vec())
            }),
            on_receive_team_message_read_receipts: forward!(tx, |value| {
                MessageEvent::ReceiveTeamMessageReadReceipts(value.to_vec())
            }),
            on_message_revoke_notifications: forward!(tx, |value| {
                MessageEvent::MessageRevokeNotifications(value.to_vec())
            }),
            on_message_pin_notification: forward!(
                tx,
                |value| MessageEvent::MessagePinNotification(value.clone())
            ),
            on_message_quick_comment_notification: forward!(tx, |value| {
                MessageEvent::MessageQuickCommentNotification(value.clone())
            }),
            on_message_deleted_notifications: forward!(tx, |value| {
                MessageEvent::MessageDeletedNotifications(value.to_vec())
            }),
            on_clear_history_notifications: forward!(tx, |value| {
                MessageEvent::ClearHistoryNotifications(value.to_vec())
            }),
            on_send_message: forward!(tx, |value| MessageEvent::SendMessage(Box::new(
                value.clone()
            ))),
            on_receive_messages_modified: forward!(tx, |value| {
                MessageEvent::ReceiveMessagesModified(value.to_vec())
            }),
        }
    }
}
