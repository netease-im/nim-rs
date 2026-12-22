use crate::*;
type TopicOnTopicsRemovedHandler = Box<dyn Fn(&[TopicRefer]) + Send + Sync>;
/// 服务事件。数据由事件持有，可在接收后跨线程使用。
///
/// ```
/// use nim::TopicEvent;
/// fn matches_event(event: &TopicEvent) -> bool {
///     matches!(event, TopicEvent::TopicAdded(..))
/// }
/// ```
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum TopicEvent {
    /// Topic 新增
    TopicAdded(Topic),
    /// Topic 移除
    TopicsRemoved(Vec<TopicRefer>),
    /// Topic 更新
    TopicUpdated(Topic),
}

#[derive(Default)]
pub(crate) struct TopicListener {
    pub(crate) on_topic_added: Option<RefHandler<Topic>>,
    pub(crate) on_topics_removed: Option<TopicOnTopicsRemovedHandler>,
    pub(crate) on_topic_updated: Option<RefHandler<Topic>>,
}

impl TopicListener {
    pub(crate) fn events(tx: crate::event_stream::EventSender<TopicEvent>) -> Self {
        Self {
            on_topic_added: forward!(tx, |value| TopicEvent::TopicAdded(value.clone())),
            on_topics_removed: forward!(tx, |value| TopicEvent::TopicsRemoved(value.to_vec())),
            on_topic_updated: forward!(tx, |value| TopicEvent::TopicUpdated(value.clone())),
        }
    }
}
