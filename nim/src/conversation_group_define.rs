use crate::*;
/// 会话分组的标识、名称和服务端扩展信息。
///
/// # 示例
///
/// ```
/// use nim::ConversationGroup;
/// let value = ConversationGroup::default();
/// assert!(value.group_id.is_empty());
/// assert!(value.name.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct ConversationGroup {
    /// 会话分组 ID
    pub group_id: String,
    /// 会话分组名称
    pub name: String,
    /// 扩展字段
    pub server_extension: Option<String>,
    /// 创建时间，默认 0。
    pub create_time: u64,
    /// 更新时间，默认 0。
    pub update_time: u64,
}
/// 会话分组操作的结果，包含分组资料和处理失败的会话。
///
/// # 示例
///
/// ```
/// use nim::ConversationGroupResult;
/// let value = ConversationGroupResult::default();
/// assert!(value.failed_list.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct ConversationGroupResult {
    /// 会话分组信息
    pub group: ConversationGroup,
    /// 失败的会话列表
    pub failed_list: Vec<ConversationOperationResult>,
}
/// 会话分组服务。客户端未初始化时返回 191001。异步请求在关闭时取消等待，丢弃 Future 不会撤销已提交的原生操作。
///
/// # 示例
///
/// ```no_run
/// fn get() -> nim::Result<nim::ConversationGroupService> {
///     nim::Client::conversation_group_service()
/// }
/// ```
#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct ConversationGroupService;
