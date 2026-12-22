use crate::*;
/// 会话内的话题资料，包含话题标识、名称及关联消息信息。
///
/// # 示例
///
/// ```
/// use nim::Topic;
/// let value = Topic::default();
/// assert!(value.topic_id.is_empty());
/// assert!(value.conversation_id.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct Topic {
    /// 话题 ID。
    pub topic_id: String,
    /// Topic 所属会话 ID
    pub conversation_id: String,
    /// Topic 名称
    pub topic_name: String,
    /// Topic 服务端扩展
    pub server_extension: Option<String>,
    /// Topic 客户端扩展
    pub client_extension: Option<String>,
    /// Topic 创建时间，默认 0。
    pub create_time: u64,
    /// Topic 更新时间，默认 0。
    pub update_time: u64,
    /// Topic 根消息客户端 ID
    pub message_client_id: String,
    /// Topic 根消息服务端 ID
    pub message_server_id: String,
    /// Topic 根消息时间，默认 0。
    pub message_time: u64,
}
/// 批量移除话题时指定的话题引用列表。
///
/// # 示例
///
/// ```
/// use nim::RemoveTopicsParams;
/// let value = RemoveTopicsParams::default();
/// assert!(value.topic_list.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct RemoveTopicsParams {
    /// 需要删除的 Topic 列表
    pub topic_list: Vec<Topic>,
}
/// 更新指定话题名称和服务端扩展信息的参数。
///
/// # 示例
///
/// ```
/// use nim::UpdateTopicParams;
/// let value = UpdateTopicParams::default();
/// assert!(value.topic_name.is_none());
/// assert!(value.server_extension.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct UpdateTopicParams {
    /// 待更新的 Topic
    pub topic: Topic,
    /// Topic 名称
    pub topic_name: Option<String>,
    /// 服务端扩展
    pub server_extension: Option<String>,
}
/// 创建话题时设置的名称、服务端扩展和本地扩展。
///
/// # 示例
///
/// ```
/// use nim::CreateTopicParams;
/// let value = CreateTopicParams::default();
/// assert!(value.topic_name.is_none());
/// assert!(value.server_extension.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct CreateTopicParams {
    /// Topic 名称
    pub topic_name: Option<String>,
    /// 服务端扩展
    pub server_extension: Option<String>,
    /// 客户端扩展
    pub client_extension: Option<String>,
}
/// 发送话题消息时使用的消息配置和话题创建参数。
///
/// # 示例
///
/// ```
/// use nim::SendTopicMessageParams;
/// let value = SendTopicMessageParams::default();
/// assert!(value.create_topic_params.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct SendTopicMessageParams {
    /// 发送消息参数
    pub send_message_params: SendMessageParams,
    /// 创建 Topic 参数。仅 topic == null 时生效
    pub create_topic_params: Option<CreateTopicParams>,
}
/// 按会话、时间范围和翻页标记查询话题的条件。
///
/// # 示例
///
/// ```
/// use nim::TopicListOption;
/// let value = TopicListOption::default();
/// assert!(value.conversation_id.is_empty());
/// assert_eq!(value.begin_time, 0);
/// ```
#[derive(Clone, Debug)]
pub struct TopicListOption {
    /// 会话 ID
    pub conversation_id: String,
    /// 起始时间，默认 0。
    pub begin_time: u64,
    /// 结束时间，0 表示当前时间，默认 0。
    pub end_time: u64,
    /// 分页偏移，首次传空字符串
    pub next_token: String,
    /// 查询锚点时间，默认 0。
    pub anchor_time: u64,
    /// 查询数量，默认 30。
    pub limit: u32,
    /// 查询方向，默认 Desc。
    pub direction: QueryDirection,
}
impl Default for TopicListOption {
    fn default() -> Self {
        Self {
            conversation_id: Default::default(),
            begin_time: Default::default(),
            end_time: Default::default(),
            next_token: Default::default(),
            anchor_time: Default::default(),
            limit: 30,
            direction: Default::default(),
        }
    }
}
/// 话题列表及下一页查询所需的标记和锚点时间。
///
/// # 示例
///
/// ```
/// use nim::TopicListResult;
/// let value = TopicListResult::default();
/// assert!(value.topic_list.is_empty());
/// assert!(value.next_token.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct TopicListResult {
    /// Topic 列表
    pub topic_list: Vec<Topic>,
    /// 下一次分页偏移
    pub next_token: String,
    /// 是否还有更多，默认 false。
    pub has_more: bool,
    /// 下一页锚点时间，默认 0。
    pub anchor_time: u64,
}
/// 查询指定话题下消息时使用的锚点、时间范围和排序条件。
///
/// # 示例
///
/// ```
/// use nim::TopicMessageListOption;
/// let value = TopicMessageListOption::default();
/// assert_eq!(value.begin_time, 0);
/// assert_eq!(value.end_time, 0);
/// ```
#[derive(Clone, Debug)]
pub struct TopicMessageListOption {
    /// Topic 对象
    pub topic: Topic,
    /// 查询开始时间。0 表示无下界，默认 0。
    pub begin_time: u64,
    /// 查询结束时间。0 表示无上界，默认 0。
    pub end_time: u64,
    /// 锚点消息
    pub anchor_message: Option<Message>,
    /// 查询数量，默认 50。
    pub limit: u32,
    /// 查询方向，默认 Desc。
    pub direction: QueryDirection,
    /// 展示排序，默认 Desc。
    pub sort_order: SortOrder,
}
impl Default for TopicMessageListOption {
    fn default() -> Self {
        Self {
            topic: Default::default(),
            begin_time: Default::default(),
            end_time: Default::default(),
            anchor_message: Default::default(),
            limit: 50,
            direction: Default::default(),
            sort_order: Default::default(),
        }
    }
}
/// 话题消息分页结果，包含消息列表和翻页锚点。
///
/// # 示例
///
/// ```
/// use nim::TopicMessageListResult;
/// let value = TopicMessageListResult::default();
/// assert!(value.reply_list.is_empty());
/// assert!(!value.has_more);
/// ```
#[derive(Clone, Debug, Default)]
pub struct TopicMessageListResult {
    /// Topic 消息列表
    pub reply_list: Vec<Message>,
    /// 是否还有更多，默认 false。
    pub has_more: bool,
    /// 下一页锚点消息
    pub anchor_message: Option<Message>,
}
/// 话题服务。客户端未初始化时返回 191001。异步请求在关闭时取消等待，丢弃 Future 不会撤销已提交的原生操作。
///
/// # 示例
///
/// ```no_run
/// fn get() -> nim::Result<nim::TopicService> {
///     nim::Client::topic_service()
/// }
/// ```
#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct TopicService;
