use crate::*;
/// 更新云端会话服务端扩展信息的参数。
///
/// # 示例
///
/// ```
/// use nim::ConversationUpdate;
/// let value = ConversationUpdate::default();
/// assert!(value.server_extension.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct ConversationUpdate {
    /// 服务端扩展字段
    pub server_extension: Option<String>,
}
/// 云端会话列表分页结果，包含会话列表和下一页偏移量。
///
/// # 示例
///
/// ```
/// use nim::ConversationResult;
/// let value = ConversationResult::default();
/// assert_eq!(value.offset, 0);
/// assert!(!value.finished);
/// ```
#[derive(Clone, Debug, Default)]
pub struct ConversationResult {
    /// 下一次拉取的偏移，默认 0。
    pub offset: u64,
    /// 数据是否拉取完毕，默认 false。
    pub finished: bool,
    /// 会话列表
    pub conversation_list: Vec<Conversation>,
}
/// 按会话类型、分组和未读状态查询云端会话的条件。
///
/// # 示例
///
/// ```
/// use nim::ConversationOption;
/// let value = ConversationOption::default();
/// assert!(value.conversation_types.is_empty());
/// assert!(value.conversation_group_ids.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct ConversationOption {
    /// 查询指定会话类型, empty: 不限制会话类型
    pub conversation_types: Vec<ConversationType>,
    /// 查询指定分组的会话, null: 查询所有分组, empty: 查询未分组的会话
    pub conversation_group_ids: Option<Vec<String>>,
    /// false: 查询所有会话, true: 查询包含未读的会话，默认 false。
    pub only_unread: bool,
}
/// 统计或订阅未读数时用于筛选会话的条件。
///
/// # 示例
///
/// ```
/// use nim::ConversationFilter;
/// let value = ConversationFilter::default();
/// assert!(value.conversation_types.is_empty());
/// assert!(value.conversation_group_id.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct ConversationFilter {
    /// 只统计指定类型的会话。空集合表示不限类型。
    pub conversation_types: std::collections::BTreeSet<ConversationType>,
    /// 只统计指定分组的会话。空字符串表示不限分组。
    pub conversation_group_id: String,
    /// 过滤免打扰会话，默认 false。
    pub ignore_muted: bool,
}
/// 云端会话服务。客户端未初始化时返回 191001。异步请求在关闭时取消等待，丢弃 Future 不会撤销已提交的原生操作。
///
/// # 示例
///
/// ```no_run
/// fn get() -> nim::Result<nim::ConversationService> {
///     nim::Client::conversation_service()
/// }
/// ```
#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct ConversationService;
