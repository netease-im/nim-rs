use crate::*;
type ChatroomQueueOnChatroomQueueDroppedHandler = Box<dyn Fn() + Send + Sync>;
type ChatroomQueueOnChatroomQueuePartClearedHandler =
    Box<dyn Fn(&[ChatroomQueueElement]) + Send + Sync>;
type ChatroomQueueOnChatroomQueueBatchUpdatedHandler =
    Box<dyn Fn(&[ChatroomQueueElement]) + Send + Sync>;
type ChatroomQueueOnChatroomQueueBatchOfferedHandler =
    Box<dyn Fn(&[ChatroomQueueElement]) + Send + Sync>;
/// 服务事件。数据由事件持有，可在接收后跨线程使用。
///
/// ```
/// use nim::ChatroomQueueEvent;
/// fn matches_event(event: &ChatroomQueueEvent) -> bool {
///     matches!(event, ChatroomQueueEvent::ChatroomQueueOffered(..))
/// }
/// ```
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum ChatroomQueueEvent {
    /// 聊天室新增队列元素
    ChatroomQueueOffered(ChatroomQueueElement),
    /// 聊天室移除队列元素
    ChatroomQueuePolled(ChatroomQueueElement),
    /// 聊天室清空队列元素
    ChatroomQueueDropped,
    /// 聊天室清理部分队列元素
    ChatroomQueuePartCleared(Vec<ChatroomQueueElement>),
    /// 聊天室批量更新队列元素
    ChatroomQueueBatchUpdated(Vec<ChatroomQueueElement>),
    /// 聊天室批量添加队列元素
    ChatroomQueueBatchOffered(Vec<ChatroomQueueElement>),
}

#[derive(Default)]
pub(crate) struct ChatroomQueueListener {
    pub(crate) on_chatroom_queue_offered: Option<RefHandler<ChatroomQueueElement>>,
    pub(crate) on_chatroom_queue_polled: Option<RefHandler<ChatroomQueueElement>>,
    pub(crate) on_chatroom_queue_dropped: Option<ChatroomQueueOnChatroomQueueDroppedHandler>,
    pub(crate) on_chatroom_queue_part_cleared:
        Option<ChatroomQueueOnChatroomQueuePartClearedHandler>,
    pub(crate) on_chatroom_queue_batch_updated:
        Option<ChatroomQueueOnChatroomQueueBatchUpdatedHandler>,
    pub(crate) on_chatroom_queue_batch_offered:
        Option<ChatroomQueueOnChatroomQueueBatchOfferedHandler>,
}

impl ChatroomQueueListener {
    pub(crate) fn events(tx: crate::event_stream::EventSender<ChatroomQueueEvent>) -> Self {
        Self {
            on_chatroom_queue_offered: forward!(tx, |value| {
                ChatroomQueueEvent::ChatroomQueueOffered(value.clone())
            }),
            on_chatroom_queue_polled: forward!(
                tx,
                |value| ChatroomQueueEvent::ChatroomQueuePolled(value.clone())
            ),
            on_chatroom_queue_dropped: forward!(tx, || ChatroomQueueEvent::ChatroomQueueDropped),
            on_chatroom_queue_part_cleared: forward!(tx, |value| {
                ChatroomQueueEvent::ChatroomQueuePartCleared(value.to_vec())
            }),
            on_chatroom_queue_batch_updated: forward!(tx, |value| {
                ChatroomQueueEvent::ChatroomQueueBatchUpdated(value.to_vec())
            }),
            on_chatroom_queue_batch_offered: forward!(tx, |value| {
                ChatroomQueueEvent::ChatroomQueueBatchOffered(value.to_vec())
            }),
        }
    }
}
