use crate::*;
type ConversationGroupOnConversationGroupDeletedHandler = Box<dyn Fn(&str) + Send + Sync>;
type ConversationGroupOnConversationsAddedToGroupHandler =
    Box<dyn Fn(&str, &[Conversation]) + Send + Sync>;
type ConversationGroupOnConversationsRemovedFromGroupHandler =
    Box<dyn Fn(&str, &[String]) + Send + Sync>;
/// 服务事件。数据由事件持有，可在接收后跨线程使用。
///
/// ```
/// use nim::ConversationGroupEvent;
/// fn matches_event(event: &ConversationGroupEvent) -> bool {
///     matches!(event, ConversationGroupEvent::ConversationGroupCreated(..))
/// }
/// ```
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum ConversationGroupEvent {
    /// 会话分组创建
    ConversationGroupCreated(ConversationGroup),
    /// 会话分组删除
    ConversationGroupDeleted(String),
    /// 会话分组更新
    ConversationGroupChanged(ConversationGroup),
    /// 会话加入会话分组
    ConversationsAddedToGroup(String, Vec<Conversation>),
    /// 会话移出会话分组
    ConversationsRemovedFromGroup(String, Vec<String>),
}

#[derive(Default)]
pub(crate) struct ConversationGroupListener {
    pub(crate) on_conversation_group_created: Option<RefHandler<ConversationGroup>>,
    pub(crate) on_conversation_group_deleted:
        Option<ConversationGroupOnConversationGroupDeletedHandler>,
    pub(crate) on_conversation_group_changed: Option<RefHandler<ConversationGroup>>,
    pub(crate) on_conversations_added_to_group:
        Option<ConversationGroupOnConversationsAddedToGroupHandler>,
    pub(crate) on_conversations_removed_from_group:
        Option<ConversationGroupOnConversationsRemovedFromGroupHandler>,
}

impl ConversationGroupListener {
    pub(crate) fn events(tx: crate::event_stream::EventSender<ConversationGroupEvent>) -> Self {
        Self {
            on_conversation_group_created: forward!(tx, |value| {
                ConversationGroupEvent::ConversationGroupCreated(value.clone())
            }),
            on_conversation_group_deleted: forward!(tx, |value| {
                ConversationGroupEvent::ConversationGroupDeleted(value.to_owned())
            }),
            on_conversation_group_changed: forward!(tx, |value| {
                ConversationGroupEvent::ConversationGroupChanged(value.clone())
            }),
            on_conversations_added_to_group: forward!(tx, |value, detail| {
                ConversationGroupEvent::ConversationsAddedToGroup(value.to_owned(), detail.to_vec())
            }),
            on_conversations_removed_from_group: forward!(tx, |value, detail| {
                ConversationGroupEvent::ConversationsRemovedFromGroup(
                    value.to_owned(),
                    detail.to_vec(),
                )
            }),
        }
    }
}
