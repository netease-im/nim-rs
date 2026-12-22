use crate::*;
type ConversationOnSyncStartedHandler = Box<dyn Fn() + Send + Sync>;
type ConversationOnSyncFinishedHandler = Box<dyn Fn() + Send + Sync>;
type ConversationOnConversationDeletedHandler = Box<dyn Fn(&[String]) + Send + Sync>;
type ConversationOnConversationChangedHandler = Box<dyn Fn(&[Conversation]) + Send + Sync>;
type ConversationOnTotalUnreadCountChangedHandler = Box<dyn Fn(u32) + Send + Sync>;
type ConversationOnUnreadCountChangedByFilterHandler =
    Box<dyn Fn(&ConversationFilter, u32) + Send + Sync>;
type ConversationOnConversationReadTimeUpdatedHandler = Box<dyn Fn(&str, i64) + Send + Sync>;
/// 服务事件。数据由事件持有，可在接收后跨线程使用。
///
/// ```
/// use nim::ConversationEvent;
/// fn matches_event(event: &ConversationEvent) -> bool {
///     matches!(event, ConversationEvent::SyncStarted)
/// }
/// ```
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum ConversationEvent {
    /// 会话同步开始
    SyncStarted,
    /// 会话同步完成
    SyncFinished,
    /// 会话同步错误
    SyncFailed(Error),
    /// 会话创建
    ConversationCreated(Box<Conversation>),
    /// 会话删除
    ConversationDeleted(Vec<String>),
    /// 会话更新
    ConversationChanged(Vec<Conversation>),
    /// 会话总未读数变更
    TotalUnreadCountChanged(u32),
    /// 根据过滤条件订阅的会话未读数变更
    UnreadCountChangedByFilter(ConversationFilter, u32),
    /// 同账号多端标记会话 ACK 通知时间戳变更
    ConversationReadTimeUpdated(String, i64),
}

#[derive(Default)]
pub(crate) struct ConversationListener {
    pub(crate) on_sync_started: Option<ConversationOnSyncStartedHandler>,
    pub(crate) on_sync_finished: Option<ConversationOnSyncFinishedHandler>,
    pub(crate) on_sync_failed: Option<RefHandler<Error>>,
    pub(crate) on_conversation_created: Option<RefHandler<Conversation>>,
    pub(crate) on_conversation_deleted: Option<ConversationOnConversationDeletedHandler>,
    pub(crate) on_conversation_changed: Option<ConversationOnConversationChangedHandler>,
    pub(crate) on_total_unread_count_changed: Option<ConversationOnTotalUnreadCountChangedHandler>,
    pub(crate) on_unread_count_changed_by_filter:
        Option<ConversationOnUnreadCountChangedByFilterHandler>,
    pub(crate) on_conversation_read_time_updated:
        Option<ConversationOnConversationReadTimeUpdatedHandler>,
}

impl ConversationListener {
    pub(crate) fn events(tx: crate::event_stream::EventSender<ConversationEvent>) -> Self {
        Self {
            on_sync_started: forward!(tx, || ConversationEvent::SyncStarted),
            on_sync_finished: forward!(tx, || ConversationEvent::SyncFinished),
            on_sync_failed: forward!(tx, |value| ConversationEvent::SyncFailed(value.clone())),
            on_conversation_created: forward!(tx, |value| ConversationEvent::ConversationCreated(
                Box::new(value.clone())
            )),
            on_conversation_deleted: forward!(tx, |value| ConversationEvent::ConversationDeleted(
                value.to_vec()
            )),
            on_conversation_changed: forward!(tx, |value| ConversationEvent::ConversationChanged(
                value.to_vec()
            )),
            on_total_unread_count_changed: forward!(tx, |value| {
                ConversationEvent::TotalUnreadCountChanged(value)
            }),
            on_unread_count_changed_by_filter: forward!(tx, |value, detail| {
                ConversationEvent::UnreadCountChangedByFilter(value.clone(), detail)
            }),
            on_conversation_read_time_updated: forward!(tx, |value, detail| {
                ConversationEvent::ConversationReadTimeUpdated(value.to_owned(), detail)
            }),
        }
    }
}
