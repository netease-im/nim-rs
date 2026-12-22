use crate::*;
type LocalConversationOnSyncStartedHandler = Box<dyn Fn() + Send + Sync>;
type LocalConversationOnSyncFinishedHandler = Box<dyn Fn() + Send + Sync>;
type LocalConversationOnConversationDeletedHandler = Box<dyn Fn(&[String]) + Send + Sync>;
type LocalConversationOnConversationChangedHandler =
    Box<dyn Fn(&[LocalConversation]) + Send + Sync>;
type LocalConversationOnTotalUnreadCountChangedHandler = Box<dyn Fn(u32) + Send + Sync>;
type LocalConversationOnUnreadCountChangedByFilterHandler =
    Box<dyn Fn(&LocalConversationFilter, u32) + Send + Sync>;
type LocalConversationOnConversationReadTimeUpdatedHandler = Box<dyn Fn(&str, i64) + Send + Sync>;
/// 服务事件。数据由事件持有，可在接收后跨线程使用。
///
/// ```
/// use nim::LocalConversationEvent;
/// fn matches_event(event: &LocalConversationEvent) -> bool {
///     matches!(event, LocalConversationEvent::SyncStarted)
/// }
/// ```
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum LocalConversationEvent {
    /// 消息云端同步开始，建议在完成之后操作数据，如果在此期间操作数据，数据不全的情况下只能操作部分数据
    SyncStarted,
    /// 消息云端同步结束，此之后可以随意操作相关会话数据
    SyncFinished,
    /// 消息云端同步失败
    SyncFailed(Error),
    /// 会话创建
    ConversationCreated(Box<LocalConversation>),
    /// 会话删除
    ConversationDeleted(Vec<String>),
    /// 会话更新 - 会话置顶 - 会话静音 - 新消息导致内容变更 - 多端内容同步变更
    ConversationChanged(Vec<LocalConversation>),
    /// 会话总未读数变更。
    TotalUnreadCountChanged(u32),
    /// 按过滤条件订阅的会话未读数发生变化。
    UnreadCountChangedByFilter(LocalConversationFilter, u32),
    /// 同账号多端标记会话 ACK 通知时间戳变更
    ConversationReadTimeUpdated(String, i64),
}

#[derive(Default)]
pub(crate) struct LocalConversationListener {
    pub(crate) on_sync_started: Option<LocalConversationOnSyncStartedHandler>,
    pub(crate) on_sync_finished: Option<LocalConversationOnSyncFinishedHandler>,
    pub(crate) on_sync_failed: Option<RefHandler<Error>>,
    pub(crate) on_conversation_created: Option<RefHandler<LocalConversation>>,
    pub(crate) on_conversation_deleted: Option<LocalConversationOnConversationDeletedHandler>,
    pub(crate) on_conversation_changed: Option<LocalConversationOnConversationChangedHandler>,
    pub(crate) on_total_unread_count_changed:
        Option<LocalConversationOnTotalUnreadCountChangedHandler>,
    pub(crate) on_unread_count_changed_by_filter:
        Option<LocalConversationOnUnreadCountChangedByFilterHandler>,
    pub(crate) on_conversation_read_time_updated:
        Option<LocalConversationOnConversationReadTimeUpdatedHandler>,
}

impl LocalConversationListener {
    pub(crate) fn events(tx: crate::event_stream::EventSender<LocalConversationEvent>) -> Self {
        Self {
            on_sync_started: forward!(tx, || LocalConversationEvent::SyncStarted),
            on_sync_finished: forward!(tx, || LocalConversationEvent::SyncFinished),
            on_sync_failed: forward!(tx, |value| LocalConversationEvent::SyncFailed(
                value.clone()
            )),
            on_conversation_created: forward!(tx, |value| {
                LocalConversationEvent::ConversationCreated(Box::new(value.clone()))
            }),
            on_conversation_deleted: forward!(tx, |value| {
                LocalConversationEvent::ConversationDeleted(value.to_vec())
            }),
            on_conversation_changed: forward!(tx, |value| {
                LocalConversationEvent::ConversationChanged(value.to_vec())
            }),
            on_total_unread_count_changed: forward!(tx, |value| {
                LocalConversationEvent::TotalUnreadCountChanged(value)
            }),
            on_unread_count_changed_by_filter: forward!(tx, |value, detail| {
                LocalConversationEvent::UnreadCountChangedByFilter(value.clone(), detail)
            }),
            on_conversation_read_time_updated: forward!(tx, |value, detail| {
                LocalConversationEvent::ConversationReadTimeUpdated(value.to_owned(), detail)
            }),
        }
    }
}
