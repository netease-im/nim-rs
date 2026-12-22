/// 向聊天室队列添加或更新元素时使用的键值、归属和保留策略。
///
/// # 示例
///
/// ```
/// use nim::ChatroomQueueOfferParams;
/// let value = ChatroomQueueOfferParams::default();
/// assert!(value.element_key.is_empty());
/// assert!(value.element_value.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct ChatroomQueueOfferParams {
    /// 元素的唯一key
    pub element_key: String,
    /// 元素的值
    pub element_value: String,
    /// 元素是否瞬态的，默认 false。
    pub transient: bool,
    /// 元素属于的账号
    pub element_owner_account_id: Option<String>,
}
/// 聊天室队列服务。仅保存 SDK 实例 ID，实例销毁后请停止使用。异步请求在关闭时取消等待，丢弃 Future 不会撤销已提交的原生操作。
///
/// # 示例
///
/// ```no_run
/// fn get(client: &nim::ChatroomClient) -> nim::Result<nim::ChatroomQueueService> {
///     client.chatroom_queue_service()
/// }
/// ```
#[derive(Clone, Copy)]
pub struct ChatroomQueueService(pub(crate) u32);
