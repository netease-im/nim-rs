use crate::*;

/// 单聊会话的已读回执，记录已读时间范围和回执操作时间。
///
/// # 示例
///
/// ```
/// use nim::P2PMessageReadReceipt;
/// let value = P2PMessageReadReceipt::default();
/// assert!(value.conversation_id.is_empty());
/// assert_eq!(value.timestamp, 0);
/// ```
#[derive(Clone, Debug, Default)]
pub struct P2PMessageReadReceipt {
    /// 会话 ID
    pub conversation_id: String,
    /// 最后一条已读消息时间, 比该时间早的消息都可以认为已读，默认 0。
    pub timestamp: u64,
    /// 最后操作时间 SDK 10.9.60，默认 0。
    pub action_time: u64,
}
/// 群消息的已读回执，包含已读和未读人数及最近已读账号。
///
/// # 示例
///
/// ```
/// use nim::TeamMessageReadReceipt;
/// let value = TeamMessageReadReceipt::default();
/// assert!(value.conversation_id.is_empty());
/// assert!(value.message_server_id.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct TeamMessageReadReceipt {
    /// 会话 ID
    pub conversation_id: String,
    /// 消息服务器 ID
    pub message_server_id: String,
    /// 消息客户端 ID
    pub message_client_id: String,
    /// 群消息已读人数，默认 0。
    pub read_count: u32,
    /// 群消息未读人数，默认 0。
    pub unread_count: u32,
    /// 群消息最新已读账号
    pub latest_read_account: Option<String>,
}
/// 群消息的已读回执详情，包含已读和未读成员账号列表。
///
/// # 示例
///
/// ```
/// use nim::TeamMessageReadReceiptDetail;
/// let value = TeamMessageReadReceiptDetail::default();
/// assert!(value.read_account_list.is_empty());
/// assert!(value.unread_account_list.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct TeamMessageReadReceiptDetail {
    /// 群消息已读回执
    pub read_receipt: TeamMessageReadReceipt,
    /// 已读账号列表
    pub read_account_list: Vec<String>,
    /// 未读账号列表
    pub unread_account_list: Vec<String>,
}
/// 语音转文字请求的音频位置、编码格式、采样率和时长。
///
/// # 示例
///
/// ```
/// use nim::VoiceToTextParams;
/// let value = VoiceToTextParams::default();
/// assert!(value.voice_path.is_empty());
/// assert!(value.voice_url.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct VoiceToTextParams {
    /// 本地语音文件路径, 若为空则使用 url
    pub voice_path: String,
    /// 语音 url, 若为空则根据 voicePath 自动上传
    pub voice_url: String,
    /// 音频类型, aac, wav, mp3, amr等
    pub mime_type: String,
    /// 采样率
    pub sample_rate: String,
    /// 语音时长, 单位毫秒，默认 0。
    pub duration: u64,
    /// 文件存储场景
    pub scene_name: String,
}
/// 按关键字、时间、会话、发送者及消息类型检索消息的条件。
///
/// # 示例
///
/// ```
/// use nim::MessageSearchParams;
/// let value = MessageSearchParams::default();
/// assert!(value.keyword.is_empty());
/// assert_eq!(value.begin_time, 0);
/// ```
#[derive(Clone, Debug)]
pub struct MessageSearchParams {
    /// 关键字
    pub keyword: String,
    /// 查询起始时间，默认 0。
    pub begin_time: u64,
    /// 查询结束时间, 0 表示当前时间，默认 0。
    pub end_time: u64,
    /// 检索会话数量，默认 0。
    pub conversation_limit: u32,
    /// 返回消息数量，默认 10。
    pub message_limit: u32,
    /// 消息排序规则，默认 Desc。
    pub sort_order: SortOrder,
    /// P2P 账号列表
    pub p2p_account_ids: Vec<String>,
    /// 高级群账号列表
    pub team_ids: Vec<String>,
    /// 发送账号列表
    pub sender_account_ids: Vec<String>,
    /// 要检索的消息类型, 为空表示查询所有消息类型
    pub message_types: Vec<MessageType>,
    /// 要检索的消息子类型, 为空表示查询所有消息子类型
    pub message_sub_types: Vec<u32>,
}
impl Default for MessageSearchParams {
    fn default() -> Self {
        Self {
            keyword: Default::default(),
            begin_time: Default::default(),
            end_time: Default::default(),
            conversation_limit: Default::default(),
            message_limit: 10,
            sort_order: Default::default(),
            p2p_account_ids: Default::default(),
            team_ids: Default::default(),
            sender_account_ids: Default::default(),
            message_types: Default::default(),
            message_sub_types: Default::default(),
        }
    }
}
native_enum! {
    /// 消息查询方向 SDK 10.9.0
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::SearchDirection;
    /// let value = SearchDirection::Backward;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum SearchDirection {
        /// 表示时间从新到旧查询
        #[default]
        Backward = 0,
        /// 表示时间从旧到新查询
        Forward = 1,
    }
}
native_enum! {
    /// 消息检索策略 SDK 10.9.0
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::SearchStrategy;
    /// let value = SearchStrategy::SQLLike;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum SearchStrategy {
        /// 表示使用 SQL LIKE 语句进行检索
        #[default]
        SQLLike = 0,
        /// 表示使用 FTS 进行检索
        FTS = 1,
    }
}
/// 消息检索参数 SDK 10.7.0
///
/// # 示例
///
/// ```
/// use nim::MessageSearchExParams;
/// let value = MessageSearchExParams::default();
/// assert!(value.conversation_id.is_none());
/// assert!(value.keyword_list.is_none());
/// ```
#[derive(Clone, Debug)]
pub struct MessageSearchExParams {
    /// 要查询的会话 ID，不指定则查询所有会话
    pub conversation_id: Option<String>,
    /// 要查询的关键字列表，为空则按发送者或消息类型查询，最多支持 5 个。当消息发送者以及消息类型均未指定时，必须设置关键字列表
    pub keyword_list: Option<Vec<String>>,
    /// 指定关键字列表匹配类型，见 SearchKeywordMathType，默认为 SearchKeywordMathTypeOr
    pub keyword_match_type: SearchKeywordMathType,
    /// 匹配消息发送者，最多支持 5 个，为空则匹配所有发送者
    pub sender_account_ids: Option<Vec<String>>,
    /// 匹配消息类型，为空则匹配所有类型
    pub message_types: Option<Vec<MessageType>>,
    /// 匹配消息子类型，为空则匹配所有子类型  10.8.20
    pub message_subtypes: Option<Vec<i32>>,
    /// 搜索的起始时间点，默认为 0（从现在开始搜索）。UTC 时间戳，单位：毫秒
    pub search_start_time: i64,
    /// 从起始时间点开始的过去时间范围，默认为 0（不限制时间范围）。24 x 60 x 60 x 1000 代表过去一天，单位：毫秒
    pub search_time_period: i64,
    /// 检索方向 SearchDirection，默认为 SearchDirectionBackward SDK 10.9.0
    pub direction: SearchDirection,
    /// 检索策略，默认为 [`SearchStrategy::FTS`]。SDK 10.9.0
    pub strategy: SearchStrategy,
    /// 搜索的数量限制，默认为 20，最大为 100
    pub limit: u32,
    /// 下一页的 token，用于分页查询
    pub page_token: Option<String>,
    /// 所有返回关联内容总数，为 true 时将计算搜索条件命中的所有数据总数，有性能损耗 SDK 10.9.40，默认 true。
    pub total_count: bool,
    /// 是否启用内置检索分词器，分词逻辑将中文按单字拆分，将连续的英文和数字进行拆分 启用内置分词器后，SDK 将只处理 keywordList 第一个关键字，且 keywordMatchType 将被忽略 仅在本地搜索 FTS 模式下有效。默认不启用 SDK 10.9.60
    pub tokenizer: bool,
}
impl Default for MessageSearchExParams {
    fn default() -> Self {
        Self {
            conversation_id: Default::default(),
            keyword_list: Default::default(),
            keyword_match_type: Default::default(),
            sender_account_ids: Default::default(),
            message_types: Default::default(),
            message_subtypes: Default::default(),
            search_start_time: Default::default(),
            search_time_period: Default::default(),
            direction: Default::default(),
            strategy: SearchStrategy::FTS,
            limit: 20,
            page_token: Default::default(),
            total_count: true,
            tokenizer: Default::default(),
        }
    }
}
/// 查询消息返回的结果项 SDK 10.7.0
///
/// # 示例
///
/// ```
/// use nim::MessageSearchItem;
/// let value = MessageSearchItem::default();
/// assert!(value.conversation_id.is_empty());
/// assert!(value.messages.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct MessageSearchItem {
    /// 会话 ID
    pub conversation_id: String,
    /// 返回的消息列表
    pub messages: Vec<Message>,
    /// 单个会话命中的数量，默认 0。
    pub count: u32,
}
/// 查询消息返回的结果 SDK 10.7.0
///
/// # 示例
///
/// ```
/// use nim::MessageSearchResult;
/// let value = MessageSearchResult::default();
/// assert_eq!(value.count, 0);
/// assert!(value.items.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct MessageSearchResult {
    /// 满足检索条件的所有消息数量，默认 0。
    pub count: u32,
    /// 单个会话的返回结果 如果查询会话 ID 不会空，则返回 items 会对应会话按指定条数检索出来的消息 如果会话 ID 为空，则为每一个会话检索出来的内容 单个 items 查出的消息按从新到旧排序 多个会话的返回结果 按每个会话的最新消息从新到旧排序
    pub items: Vec<MessageSearchItem>,
    /// 下次请求的 token，两次查询参数必须一致
    pub next_page_token: String,
}
native_enum! {
    /// AI 流式消息停止操作类型 SDK 10.8.30
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::MessageAIStreamStopOpType;
    /// let value = MessageAIStreamStopOpType::Default;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum MessageAIStreamStopOpType {
        /// 停止输出保持现状
        #[default]
        Default = 0,
        /// 停止并撤回消息
        Revoke = 1,
        /// 停止并更新消息内容
        Update = 2,
    }
}
/// 停止数字人流式输出配置参数 SDK 10.8.30
///
/// # 示例
///
/// ```
/// use nim::MessageAIStreamStopParams;
/// let value = MessageAIStreamStopParams::default();
/// assert_eq!(value.operation_type, nim::MessageAIStreamStopOpType::Default);
/// assert!(value.update_content.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct MessageAIStreamStopParams {
    /// 停止流式消息的操作类型，默认 Default。
    pub operation_type: MessageAIStreamStopOpType,
    /// 更新的消息内容，仅当 `operation_type` 为 [`MessageAIStreamStopOpType::Update`] 时有效。
    pub update_content: Option<String>,
}
native_enum! {
    /// AI 消息重生操作类型 SDK 10.8.30
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::MessageAIRegenOpType;
    /// let value = MessageAIRegenOpType::Update;
    /// assert_eq!(i32::from(value), 1);
    /// ```
    pub enum MessageAIRegenOpType {
        /// 更新消息，不会生成新消息，基于原有消息更新
        #[default]
        Update = 1,
        /// 生成一条新消息
        New = 2,
    }
}
/// 重新生成 AI 回复消息参数 SDK 10.8.30
///
/// # 示例
///
/// ```
/// use nim::MessageAIRegenParams;
/// let value = MessageAIRegenParams::default();
/// assert_eq!(value.operation_type, nim::MessageAIRegenOpType::Update);
/// ```
#[derive(Clone, Debug, Default)]
pub struct MessageAIRegenParams {
    /// 重新输出数字人消息操作类型，默认 Update。
    pub operation_type: MessageAIRegenOpType,
}
native_enum! {
    /// 通知来源 SDK 10.11.15
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::NotificationSource;
    /// let value = NotificationSource::Unknown;
    /// assert_eq!(i32::from(value), -1);
    /// ```
    pub enum NotificationSource {
        /// 未知（超大群同步不区分离线和漫游）
        #[default]
        Unknown = -1,
        /// 在线
        Online = 0,
        /// 离线
        Offline = 1,
        /// 漫游
        Roaming = 2,
    }
}
/// 消息撤回通知，包含消息引用、撤回者、撤回方式和附言。
///
/// # 示例
///
/// ```
/// use nim::MessageRevokeNotification;
/// let value = MessageRevokeNotification::default();
/// assert!(value.message.is_none());
/// assert!(value.server_extension.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct MessageRevokeNotification {
    /// 被撤回的消息引用
    pub message_refer: MessageRefer,
    /// 原始消息 SDK 10.9.1
    pub message: Option<Message>,
    /// 扩展信息
    pub server_extension: Option<String>,
    /// 附言
    pub postscript: Option<String>,
    /// 消息撤回者账号
    pub revoke_account_id: String,
    /// 消息撤回类型，默认 Undefined。
    pub revoke_type: MessageRevokeType,
    /// 第三方回调传入的自定义扩展字段
    pub callback_extension: Option<String>,
    /// 通知来源，超大群同步不区分离线和漫游 SDK 10.11.15，默认 Unknown。
    pub notification_source: NotificationSource,
}
native_enum! {
    /// 消息标记的当前状态或变更动作。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::MessagePinState;
    /// let value = MessagePinState::NotPinned;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum MessagePinState {
        /// 未 pin
        #[default]
        NotPinned = 0,
        /// 已 PIN
        Pinned = 1,
        /// 已 PIN 状态更新
        Updated = 2,
    }
}
/// 消息标记状态变更通知及对应标记记录。
///
/// # 示例
///
/// ```
/// use nim::MessagePinNotification;
/// let value = MessagePinNotification::default();
/// assert_eq!(value.pin_state, nim::MessagePinState::NotPinned);
/// ```
#[derive(Clone, Debug, Default)]
pub struct MessagePinNotification {
    /// 消息 PIN 状态，默认 NotPinned。
    pub pin_state: MessagePinState,
    /// 消息相关的PIN信息
    pub pin: MessagePin,
}
native_enum! {
    /// 快捷评论的操作类型，区分添加和移除。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::MessageQuickCommentType;
    /// let value = MessageQuickCommentType::Add;
    /// assert_eq!(i32::from(value), 1);
    /// ```
    pub enum MessageQuickCommentType {
        /// 添加快捷评论
        #[default]
        Add = 1,
        /// 删除快捷评论
        Remove = 2,
    }
}
/// 消息快捷评论新增或移除通知。
///
/// # 示例
///
/// ```
/// use nim::MessageQuickCommentNotification;
/// let value = MessageQuickCommentNotification::default();
/// assert_eq!(value.operation_type, nim::MessageQuickCommentType::Add);
/// ```
#[derive(Clone, Debug, Default)]
pub struct MessageQuickCommentNotification {
    /// 快捷评论操作类型，默认 Add。
    pub operation_type: MessageQuickCommentType,
    /// 快捷评论
    pub quick_comment: MessageQuickComment,
}
/// 消息删除通知，包含被删除消息的引用和删除时间。
///
/// # 示例
///
/// ```
/// use nim::MessageDeletedNotification;
/// let value = MessageDeletedNotification::default();
/// assert!(value.message.is_none());
/// assert_eq!(value.delete_time, 0);
/// ```
#[derive(Clone, Debug, Default)]
pub struct MessageDeletedNotification {
    /// 被删除的消息引用
    pub message_refer: MessageRefer,
    /// 原始消息 SDK 10.9.1
    pub message: Option<Message>,
    /// 被删除的时间，默认 0。
    pub delete_time: u64,
    /// 被删除时填入的扩展字段
    pub server_extension: Option<String>,
}
/// 会话历史消息清空通知，记录目标会话和删除时间。
///
/// # 示例
///
/// ```
/// use nim::ClearHistoryNotification;
/// let value = ClearHistoryNotification::default();
/// assert!(value.conversation_id.is_empty());
/// assert_eq!(value.delete_time, 0);
/// ```
#[derive(Clone, Debug, Default)]
pub struct ClearHistoryNotification {
    /// 会话 ID
    pub conversation_id: String,
    /// 被删除的时间，默认 0。
    pub delete_time: u64,
    /// 被删除时填入的扩展字段
    pub server_extension: Option<String>,
}
/// 消息服务。客户端未初始化时返回 191001。异步请求在关闭时取消等待，丢弃 Future 不会撤销已提交的原生操作。
///
/// # 示例
///
/// ```no_run
/// fn get() -> nim::Result<nim::MessageService> {
///     nim::Client::message_service()
/// }
/// ```
#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct MessageService;
