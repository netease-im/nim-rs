use crate::*;
type ChatroomOnReceiveMessagesHandler = Box<dyn Fn(&[ChatroomMessage]) + Send + Sync>;
type ChatroomOnChatroomMemberExitHandler = Box<dyn Fn(&str) + Send + Sync>;
type ChatroomOnChatroomMemberRoleUpdatedHandler =
    Box<dyn Fn(ChatroomMemberRole, &ChatroomMember) + Send + Sync>;
type ChatroomOnSelfChatBannedUpdatedHandler = Box<dyn Fn(bool) + Send + Sync>;
type ChatroomOnSelfTempChatBannedUpdatedHandler = Box<dyn Fn(bool, u64) + Send + Sync>;
type ChatroomOnChatroomChatBannedUpdatedHandler = Box<dyn Fn(bool) + Send + Sync>;
type ChatroomOnMessageRevokedNotificationHandler = Box<dyn Fn(&str, u64) + Send + Sync>;
type ChatroomOnChatroomTagsUpdatedHandler = Box<dyn Fn(&[String]) + Send + Sync>;
/// 服务事件。数据由事件持有，可在接收后跨线程使用。
///
/// ```
/// use nim::ChatroomEvent;
/// fn matches_event(event: &ChatroomEvent) -> bool {
///     matches!(event, ChatroomEvent::ReceiveMessages(..))
/// }
/// ```
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum ChatroomEvent {
    /// 收到新消息
    ReceiveMessages(Vec<ChatroomMessage>),
    /// 聊天室成员进入
    ChatroomMemberEnter(ChatroomMember),
    /// 聊天室成员退出
    ChatroomMemberExit(String),
    /// 成员角色更新
    ChatroomMemberRoleUpdated(ChatroomMemberRole, ChatroomMember),
    /// 成员信息更新
    ChatroomMemberInfoUpdated(ChatroomMember),
    /// 自己的禁言状态变更
    SelfChatBannedUpdated(bool),
    /// 自己的临时禁言状态变更
    SelfTempChatBannedUpdated(bool, u64),
    /// 聊天室信息更新
    ChatroomInfoUpdated(ChatroomInfo),
    /// 聊天室禁言状态更新
    ChatroomChatBannedUpdated(bool),
    /// 消息撤回
    MessageRevokedNotification(String, u64),
    /// 更新角色标签
    ChatroomTagsUpdated(Vec<String>),
    /// 本端发送消息状态
    SendMessage(Box<ChatroomMessage>),
}

#[derive(Default)]
pub(crate) struct ChatroomListener {
    pub(crate) on_receive_messages: Option<ChatroomOnReceiveMessagesHandler>,
    pub(crate) on_chatroom_member_enter: Option<RefHandler<ChatroomMember>>,
    pub(crate) on_chatroom_member_exit: Option<ChatroomOnChatroomMemberExitHandler>,
    pub(crate) on_chatroom_member_role_updated: Option<ChatroomOnChatroomMemberRoleUpdatedHandler>,
    pub(crate) on_chatroom_member_info_updated: Option<RefHandler<ChatroomMember>>,
    pub(crate) on_self_chat_banned_updated: Option<ChatroomOnSelfChatBannedUpdatedHandler>,
    pub(crate) on_self_temp_chat_banned_updated: Option<ChatroomOnSelfTempChatBannedUpdatedHandler>,
    pub(crate) on_chatroom_info_updated: Option<RefHandler<ChatroomInfo>>,
    pub(crate) on_chatroom_chat_banned_updated: Option<ChatroomOnChatroomChatBannedUpdatedHandler>,
    pub(crate) on_message_revoked_notification: Option<ChatroomOnMessageRevokedNotificationHandler>,
    pub(crate) on_chatroom_tags_updated: Option<ChatroomOnChatroomTagsUpdatedHandler>,
    pub(crate) on_send_message: Option<RefHandler<ChatroomMessage>>,
}

impl ChatroomListener {
    pub(crate) fn events(tx: crate::event_stream::EventSender<ChatroomEvent>) -> Self {
        Self {
            on_receive_messages: forward!(tx, |value| ChatroomEvent::ReceiveMessages(
                value.to_vec()
            )),
            on_chatroom_member_enter: forward!(tx, |value| ChatroomEvent::ChatroomMemberEnter(
                value.clone()
            )),
            on_chatroom_member_exit: forward!(tx, |value| ChatroomEvent::ChatroomMemberExit(
                value.to_owned()
            )),
            on_chatroom_member_role_updated: forward!(tx, |value, detail| {
                ChatroomEvent::ChatroomMemberRoleUpdated(value, detail.clone())
            }),
            on_chatroom_member_info_updated: forward!(tx, |value| {
                ChatroomEvent::ChatroomMemberInfoUpdated(value.clone())
            }),
            on_self_chat_banned_updated: forward!(
                tx,
                |value| ChatroomEvent::SelfChatBannedUpdated(value)
            ),
            on_self_temp_chat_banned_updated: forward!(tx, |value, detail| {
                ChatroomEvent::SelfTempChatBannedUpdated(value, detail)
            }),
            on_chatroom_info_updated: forward!(tx, |value| ChatroomEvent::ChatroomInfoUpdated(
                value.clone()
            )),
            on_chatroom_chat_banned_updated: forward!(tx, |value| {
                ChatroomEvent::ChatroomChatBannedUpdated(value)
            }),
            on_message_revoked_notification: forward!(tx, |value, detail| {
                ChatroomEvent::MessageRevokedNotification(value.to_owned(), detail)
            }),
            on_chatroom_tags_updated: forward!(tx, |value| ChatroomEvent::ChatroomTagsUpdated(
                value.to_vec()
            )),
            on_send_message: forward!(tx, |value| ChatroomEvent::SendMessage(Box::new(
                value.clone()
            ))),
        }
    }
}
