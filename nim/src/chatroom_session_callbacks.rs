use crate::*;
type ChatroomSessionOnChatroomStatusHandler =
    Box<dyn Fn(ChatroomStatus, Option<&Error>) + Send + Sync>;
type ChatroomSessionOnChatroomEnteredHandler = Box<dyn Fn() + Send + Sync>;
type ChatroomSessionOnChatroomExitedHandler = Box<dyn Fn(Option<&Error>) + Send + Sync>;
/// 服务事件。数据由事件持有，可在接收后跨线程使用。
///
/// ```
/// use nim::ChatroomClientEvent;
/// fn matches_event(event: &ChatroomClientEvent) -> bool {
///     matches!(event, ChatroomClientEvent::ChatroomStatus(..))
/// }
/// ```
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum ChatroomClientEvent {
    /// 聊天室状态
    ChatroomStatus(ChatroomStatus, Option<Error>),
    /// 进入聊天室
    ChatroomEntered,
    /// 退出聊天室
    ChatroomExited(Option<Error>),
    /// 自己被踢出聊天室
    ChatroomKicked(ChatroomKickedInfo),
}

#[derive(Default)]
pub(crate) struct ChatroomClientListener {
    pub(crate) on_chatroom_status: Option<ChatroomSessionOnChatroomStatusHandler>,
    pub(crate) on_chatroom_entered: Option<ChatroomSessionOnChatroomEnteredHandler>,
    pub(crate) on_chatroom_exited: Option<ChatroomSessionOnChatroomExitedHandler>,
    pub(crate) on_chatroom_kicked: Option<RefHandler<ChatroomKickedInfo>>,
}

impl ChatroomClientListener {
    pub(crate) fn events(tx: crate::event_stream::EventSender<ChatroomClientEvent>) -> Self {
        Self {
            on_chatroom_status: forward!(tx, |value, detail| ChatroomClientEvent::ChatroomStatus(
                value,
                detail.cloned()
            )),
            on_chatroom_entered: forward!(tx, || ChatroomClientEvent::ChatroomEntered),
            on_chatroom_exited: forward!(tx, |value| ChatroomClientEvent::ChatroomExited(
                value.cloned()
            )),
            on_chatroom_kicked: forward!(tx, |value| ChatroomClientEvent::ChatroomKicked(
                value.clone()
            )),
        }
    }
}
