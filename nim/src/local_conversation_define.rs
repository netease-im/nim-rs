use crate::*;
/// 本地会话信息 SDK 10.8.0
///
/// # 示例
///
/// ```
/// use nim::LocalConversation;
/// let value = LocalConversation::default();
/// assert!(value.conversation_id.is_empty());
/// assert_eq!(value.r#type, nim::ConversationType::Unknown);
/// ```
#[derive(Clone, Debug, Default)]
pub struct LocalConversation {
    /// 会话 ID
    pub conversation_id: String,
    /// 会话类型，默认 Unknown。
    pub r#type: ConversationType,
    /// 会话名称，根据不同的会话类型显示相应的名称 - P2P：显示对方的用户名 - Team：显示群名 - SuperTeam：显示群名
    pub name: Option<String>,
    /// 会话头像名称，根据不同的会话类型显示相应的名称 - P2P：显示对方的用户名 - 好友备注 -＞ 用户名称 -＞ 用户ID - Team：显示群名 - 群名称 -＞ 群ID - SuperTeam：显示群名 - 群名称 -＞ 群ID
    pub avatar: Option<String>,
    /// 会话静音状态，根据不同的会话类型显示相应的状态 - P2P：获取或者设置对方的静音状态 - Team：获取或者设置群对的静音状态 - SuperTeam：获取或者设置群对的静音状态，默认 false。
    pub mute: bool,
    /// 会话置顶状态，默认 false。
    pub stick_top: bool,
    /// 会话本地扩展字段，不会多端同步
    pub local_extension: Option<String>,
    /// 会话所属的最近一条消息
    pub last_message: Option<LastMessage>,
    /// 会话未读消息计数，默认 0。
    pub unread_count: u32,
    /// 会话排序字段 - 置顶默认排最前，多条置顶内按默认会话创建时间排序
    pub sort_order: u64,
    /// 会话创建时间戳，默认 0。
    pub create_time: u64,
    /// 会话更新时间戳，默认 0。
    pub update_time: u64,
}
/// 本地会话查询结果 SDK 10.8.0
///
/// # 示例
///
/// ```
/// use nim::LocalConversationResult;
/// let value = LocalConversationResult::default();
/// assert_eq!(value.offset, 0);
/// assert!(!value.finished);
/// ```
#[derive(Clone, Debug, Default)]
pub struct LocalConversationResult {
    /// 下一次偏移量，默认 0。
    pub offset: u32,
    /// 数据是否拉取完毕，true 表示拉取完毕，false 表示还有数据，默认 false。
    pub finished: bool,
    /// 本地会话列表
    pub conversation_list: Vec<LocalConversation>,
}
/// 本地会话查询选项 SDK 10.8.0
///
/// # 示例
///
/// ```
/// use nim::LocalConversationOption;
/// let value = LocalConversationOption::default();
/// assert!(value.conversation_types.is_empty());
/// assert!(!value.only_unread);
/// ```
#[derive(Clone, Debug, Default)]
pub struct LocalConversationOption {
    /// 查询指定会话类型，留空表示不限制会话类型
    pub conversation_types: Vec<ConversationType>,
    /// 是否仅返回有未读消息的会话，true 表示只返回有未读消息的会话，false 表示返回所有会话，默认 false。
    pub only_unread: bool,
}
/// 本地会话过滤条件 SDK 10.8.0
///
/// # 示例
///
/// ```
/// use nim::LocalConversationFilter;
/// let value = LocalConversationFilter::default();
/// assert!(value.conversation_types.is_empty());
/// assert!(!value.ignore_muted);
/// ```
#[derive(Clone, Debug, Default)]
pub struct LocalConversationFilter {
    /// 过滤指定会话类型，留空表示不限制会话类型
    pub conversation_types: Vec<ConversationType>,
    /// 是否过滤免打扰的会话类型，true 表示过滤免打扰的会话，false 表示不过滤，默认 false。
    pub ignore_muted: bool,
}
/// 本地会话服务。客户端未初始化时返回 191001。异步请求在关闭时取消等待，丢弃 Future 不会撤销已提交的原生操作。
///
/// # 示例
///
/// ```no_run
/// fn get() -> nim::Result<nim::LocalConversationService> {
///     nim::Client::local_conversation_service()
/// }
/// ```
#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct LocalConversationService;
