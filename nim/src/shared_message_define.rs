use crate::*;

/// 批量操作中单个会话的标识及对应错误信息。
///
/// # 示例
///
/// ```
/// use nim::ConversationOperationResult;
/// let value = ConversationOperationResult::default();
/// assert!(value.conversation_id.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct ConversationOperationResult {
    /// 会话标识
    pub conversation_id: String,
    /// 错误
    pub error: Error,
}
/// 消息的错误码和已读回执发送状态。
///
/// # 示例
///
/// ```
/// assert_eq!(nim::MessageStatus::default().error_code, 200);
/// ```
#[derive(Clone, Debug)]
pub struct MessageStatus {
    /// 消息发送失败后的错误码信息，默认 200。
    pub error_code: u32,
    /// 群消息开启已读回执配置，当 MessageConfig::readReceiptEnabled 为 true 时，其他端收到消息后需要发送已读回执请求，该字段记录是否已经发送过已读回执请求，避免重复发送，默认 false。
    pub read_receipt_sent: bool,
}
impl Default for MessageStatus {
    fn default() -> Self {
        Self {
            error_code: 200,
            read_receipt_sent: Default::default(),
        }
    }
}
/// 控制消息的回执、会话更新、历史记录、漫游、多端同步和未读计数。
///
/// # 示例
///
/// ```
/// use nim::MessageConfig;
/// let value = MessageConfig::default();
/// assert!(!value.read_receipt_enabled);
/// assert!(value.last_message_update_enabled);
/// ```
#[derive(Clone, Debug)]
pub struct MessageConfig {
    /// 是否需要消息已读回执信息，默认 false。
    pub read_receipt_enabled: bool,
    /// 是否需要更新消息所属的会话信息，默认 true。
    pub last_message_update_enabled: bool,
    /// 是否需要存历史消息，默认 true。
    pub history_enabled: bool,
    /// 是否需要存漫游消息，默认 true。
    pub roaming_enabled: bool,
    /// 是否需要发送方多端在线同步消息，默认 true。
    pub online_sync_enabled: bool,
    /// 是否需要存离线消息，默认 true。
    pub offline_enabled: bool,
    /// 是否需要计未读，默认 true。
    pub unread_enabled: bool,
}
impl Default for MessageConfig {
    fn default() -> Self {
        Self {
            read_receipt_enabled: Default::default(),
            last_message_update_enabled: true,
            history_enabled: true,
            roaming_enabled: true,
            online_sync_enabled: true,
            offline_enabled: true,
            unread_enabled: true,
        }
    }
}
/// 消息推送开关、显示内容、附加数据及强制推送对象。
///
/// # 示例
///
/// ```
/// use nim::MessagePushConfig;
/// let value = MessagePushConfig::default();
/// assert!(value.push_enabled);
/// assert!(value.push_nick_enabled);
/// ```
#[derive(Clone, Debug)]
pub struct MessagePushConfig {
    /// 是否需要推送消息，默认 true。
    pub push_enabled: bool,
    /// 是否需要推送消息发送者昵称，默认 true。
    pub push_nick_enabled: bool,
    /// 推送文本
    pub push_content: String,
    /// 推送数据
    pub push_payload: String,
    /// 是否强制推送, 忽略用户提醒相关设置，默认 false。
    pub force_push: bool,
    /// 强制推送文案
    pub force_push_content: String,
    /// 强制推送目标账号列表
    pub force_push_account_ids: Vec<String>,
}
impl Default for MessagePushConfig {
    fn default() -> Self {
        Self {
            push_enabled: true,
            push_nick_enabled: true,
            push_content: Default::default(),
            push_payload: Default::default(),
            force_push: Default::default(),
            force_push_content: Default::default(),
            force_push_account_ids: Default::default(),
        }
    }
}
/// 消息抄送开关及抄送目标环境。
///
/// # 示例
///
/// ```
/// use nim::MessageRouteConfig;
/// let value = MessageRouteConfig::default();
/// assert!(value.route_enabled);
/// assert!(value.route_environment.is_none());
/// ```
#[derive(Clone, Debug)]
pub struct MessageRouteConfig {
    /// 是否需要路由消息，默认 true。
    pub route_enabled: bool,
    /// 路由环境变量, 用于指向不同的抄送, 第三方回调等配置
    pub route_environment: Option<String>,
}
impl Default for MessageRouteConfig {
    fn default() -> Self {
        Self {
            route_enabled: true,
            route_environment: Default::default(),
        }
    }
}
/// 消息内容安全检测开关、业务标识和自定义检测内容。
///
/// # 示例
///
/// ```
/// use nim::MessageAntispamConfig;
/// let value = MessageAntispamConfig::default();
/// assert!(value.antispam_enabled);
/// assert!(value.antispam_business_id.is_none());
/// ```
#[derive(Clone, Debug)]
pub struct MessageAntispamConfig {
    /// 指定是否需要过安全通，默认 true。
    pub antispam_enabled: bool,
    /// 指定易盾业务id, 而不使用云信后台配置的
    pub antispam_business_id: Option<String>,
    /// 自定义消息中需要反垃圾的内容(仅当消息类型为自定义消息时有效), json 格式, 长度不超过 5000 字节, 字段如下 type: int, 1: 文本, 2: 图片, 3: 视频 data: string, 文本内容/图片地址/视频地址
    pub antispam_custom_message: Option<String>,
    /// 易盾反作弊(辅助检测数据), json格式, 限制长度 1024 字节
    pub antispam_cheating: Option<String>,
    /// 易盾反垃圾(增强检测数据), json格式, 限制长度 1024 字节
    pub antispam_extension: Option<String>,
}
impl Default for MessageAntispamConfig {
    fn default() -> Self {
        Self {
            antispam_enabled: true,
            antispam_business_id: Default::default(),
            antispam_custom_message: Default::default(),
            antispam_cheating: Default::default(),
            antispam_extension: Default::default(),
        }
    }
}
/// 机器人消息的目标账号、主题、功能和自定义内容。
///
/// # 示例
///
/// ```
/// use nim::MessageRobotConfig;
/// let value = MessageRobotConfig::default();
/// assert!(value.account_id.is_none());
/// assert!(value.topic.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct MessageRobotConfig {
    /// 机器人账号, 仅群聊有效
    pub account_id: Option<String>,
    /// 机器人消息话题
    pub topic: Option<String>,
    /// 机器人具体功能, 用户可以自定义输入
    pub function: Option<String>,
    /// 机器人自定义内容
    pub custom_content: Option<String>,
}
/// 用于定位话题的会话 ID、话题 ID 和创建时间。
///
/// # 示例
///
/// ```
/// use nim::TopicRefer;
/// let value = TopicRefer::default();
/// assert!(value.conversation_id.is_empty());
/// assert!(value.topic_id.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct TopicRefer {
    /// 会话 ID
    pub conversation_id: String,
    /// 话题 ID。
    pub topic_id: String,
    /// Topic 创建时间，默认 0。
    pub create_time: u64,
}
native_enum! {
    /// 消息与 AI 数字人的交互状态，区分提及数字人和数字人回复。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::MessageAIStatus;
    /// let value = MessageAIStatus::Unknown;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum MessageAIStatus {
        /// 未知
        #[default]
        Unknown = 0,
        /// 表示是一个艾特数字人的消息
        At = 1,
        /// 表示是数字人响应艾特的消息
        Response = 2,
    }
}
native_enum! {
    /// AI 流式消息状态 SDK 10.8.30
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::MessageAIStreamStatus;
    /// let value = MessageAIStreamStatus::Streaming;
    /// assert_eq!(i32::from(value), -1);
    /// ```
    pub enum MessageAIStreamStatus {
        /// 流式过程中（本地状态，其他为服务器状态）
        #[default]
        Streaming = -1,
        /// 非流式状态
        None = 0,
        /// 占位
        Placeholder = 1,
        /// 停止输出
        Cancel = 2,
        /// 停止并更新
        Update = 3,
        /// 输出完成
        Complete = 4,
        /// 服务器异常终止
        Exception = 5,
    }
}
/// 消息 AI RAG 信息 SDK 10.8.30
///
/// # 示例
///
/// ```
/// use nim::AIRAGInfo;
/// let value = AIRAGInfo::default();
/// assert!(value.name.is_empty());
/// assert!(value.description.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct AIRAGInfo {
    /// 引用资源的名称
    pub name: String,
    /// 引用资源的描述
    pub description: String,
    /// 引用资源的图标
    pub icon: String,
    /// 引用资源的链接
    pub url: String,
    /// 引用资源的标题
    pub title: String,
    /// 引用资源的时间，默认 0。
    pub time: i64,
}
/// 消息 AI 流式消息分片信息 SDK 10.8.30
///
/// # 示例
///
/// ```
/// use nim::MessageAIStreamChunk;
/// let value = MessageAIStreamChunk::default();
/// assert!(value.content.is_empty());
/// assert_eq!(value.message_time, 0);
/// ```
#[derive(Clone, Debug, Default)]
pub struct MessageAIStreamChunk {
    /// 流式消息回复分片文本
    pub content: String,
    /// 流式消息时间，即占位消息时间，默认 0。
    pub message_time: i64,
    /// 流式消息当前分片时间，chunkTime ＞= messageTime，默认 0。
    pub chunk_time: i64,
    /// 类型，当前仅支持 0 表示文本，默认 0。
    pub r#type: i32,
    /// 分片序号，从 0 开始，默认 0。
    pub index: u32,
}
/// 消息 AI 相关配置
///
/// # 示例
///
/// ```
/// use nim::MessageAIConfig;
/// let value = MessageAIConfig::default();
/// assert!(value.account_id.is_empty());
/// assert_eq!(value.ai_status, nim::MessageAIStatus::Unknown);
/// ```
#[derive(Clone, Debug)]
pub struct MessageAIConfig {
    /// 数字人账号信息
    pub account_id: String,
    /// 缺省表示普通消息，默认 Unknown。
    pub ai_status: MessageAIStatus,
    /// 是否是流式消息 SDK 10.8.30，默认 false。
    pub ai_stream: bool,
    /// 流式消息状态 SDK 10.8.30，默认 None。
    pub ai_stream_status: MessageAIStreamStatus,
    /// AI RAG(Retrieval-Augmented Generation) 信息 SDK 10.8.30
    pub ai_rags: Option<Vec<AIRAGInfo>>,
    /// 流式消息的分片信息 SDK 10.8.30
    pub ai_stream_last_chunk: Option<MessageAIStreamChunk>,
}
impl Default for MessageAIConfig {
    fn default() -> Self {
        Self {
            account_id: Default::default(),
            ai_status: Default::default(),
            ai_stream: Default::default(),
            ai_stream_status: MessageAIStreamStatus::None,
            ai_rags: Default::default(),
            ai_stream_last_chunk: Default::default(),
        }
    }
}
native_enum! {
    /// 流式消息状态 SDK 10.9.10
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::MessageStreamStatus;
    /// let value = MessageStreamStatus::Streaming;
    /// assert_eq!(i32::from(value), -1);
    /// ```
    pub enum MessageStreamStatus {
        /// 流式过程中（本地状态，其他为服务器状态）
        #[default]
        Streaming = -1,
        /// 非流式状态
        None = 0,
        /// 占位
        Placeholder = 1,
        /// 停止输出
        Stopped = 2,
        /// 停止并更新
        Updated = 3,
        /// 输出完成
        Generated = 4,
        /// 服务器异常终止
        Aborted = 5,
    }
}
/// 消息流式消息分片信息 SDK 10.9.10
///
/// # 示例
///
/// ```
/// use nim::MessageStreamChunk;
/// let value = MessageStreamChunk::default();
/// assert!(value.content.is_empty());
/// assert_eq!(value.message_time, 0);
/// ```
#[derive(Clone, Debug, Default)]
pub struct MessageStreamChunk {
    /// 流式消息回复分片文本
    pub content: String,
    /// 流式消息时间，即占位消息时间，默认 0。
    pub message_time: i64,
    /// 流式消息当前分片时间，chunkTime ＞= messageTime，默认 0。
    pub chunk_time: i64,
    /// 类型，当前仅支持 0 表示文本，默认 0。
    pub r#type: i32,
    /// 分片序号，从 0 开始，默认 0。
    pub index: u32,
}
/// 消息体当中的流式相关配置字段 SDK 10.9.10
///
/// # 示例
///
/// ```
/// use nim::MessageStreamConfig;
/// let value = MessageStreamConfig::default();
/// assert_eq!(value.status, nim::MessageStreamStatus::None);
/// assert!(value.rags.is_none());
/// ```
#[derive(Clone, Debug)]
pub struct MessageStreamConfig {
    /// 流式消息状态，默认 None。
    pub status: MessageStreamStatus,
    /// AI RAG(Retrieval-Augmented Generation) 信息 SDK 10.9.50
    pub rags: Option<Vec<AIRAGInfo>>,
    /// 流式消息最近一个分片，流式过程中才有该字段，最终完整消息无此字段
    pub last_chunk: Option<MessageStreamChunk>,
}
impl Default for MessageStreamConfig {
    fn default() -> Self {
        Self {
            status: MessageStreamStatus::None,
            rags: Default::default(),
            last_chunk: Default::default(),
        }
    }
}
native_enum! {
    /// 消息送达来源，区分在线、离线和漫游消息。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::MessageSource;
    /// let value = MessageSource::Unknown;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum MessageSource {
        /// 未知消息
        #[default]
        Unknown = 0,
        /// 在线消息
        Online = 1,
        /// 离线消息
        Offline = 2,
        /// 漫游消息
        Roaming = 3,
    }
}
/// 即时消息，包含所属会话、收发双方、消息内容、附件及状态。
///
/// # 示例
///
/// ```
/// use nim::Message;
/// let value = Message::default();
/// assert!(value.message_client_id.is_empty());
/// assert!(value.message_server_id.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct Message {
    /// 客户端消息 ID
    pub message_client_id: String,
    /// 服务端消息 ID
    pub message_server_id: String,
    /// 消息时间，默认 0。
    pub create_time: u64,
    /// 消息发送者账号
    pub sender_id: String,
    /// 消息发送者发送该消息时那一刻的昵称
    pub sender_name: String,
    /// 消息接收者账号
    pub receiver_id: String,
    /// 消息所属会话类型，默认 Unknown。
    pub conversation_type: ConversationType,
    /// 消息所属会话 ID
    pub conversation_id: String,
    /// 消息类型，默认 Text。
    pub message_type: MessageType,
    /// 消息子类型，默认 0。
    pub sub_type: u32,
    /// 音频消息状态，默认 0。
    pub audio_state: u32,
    /// 消息文本
    pub text: String,
    /// IM 发送图片、音频、视频、文件、位置或话单时，须提供对应类型的附件。
    /// raw 为空时 SDK 根据结构化字段生成内容。用作分页锚点或取消上传时可省略附件。
    pub attachment: Option<MessageAttachment>,
    /// 服务端扩展
    pub server_extension: Option<String>,
    /// 本地扩展
    pub local_extension: Option<String>,
    /// 回调扩展
    pub callback_extension: Option<String>,
    /// 消息发送状态
    pub sending_state: Option<MessageSendingState>,
    /// 附件上传状态
    pub attachment_upload_state: Option<MessageAttachmentUploadState>,
    /// 消息状态
    pub message_status: MessageStatus,
    /// 消息相关配置
    pub message_config: MessageConfig,
    /// 推送相关配置
    pub push_config: MessagePushConfig,
    /// 路由抄送相关配置
    pub route_config: MessageRouteConfig,
    /// 反垃圾相关配置
    pub antispam_config: MessageAntispamConfig,
    /// 机器人相关配置
    pub robot_config: MessageRobotConfig,
    /// Thread 消息引用
    pub thread_root: Option<MessageRefer>,
    /// 回复消息引用
    pub thread_reply: Option<MessageRefer>,
    /// Topic 引用
    pub topic_refer: Option<TopicRefer>,
    /// 消息发送者是否是自己，默认 false。
    pub is_self: bool,
    /// 消息是否已经被删除 SDK 10.8.30，默认 false。
    pub is_deleted: bool,
    /// AI 数字人相关信息
    pub ai_config: Option<MessageAIConfig>,
    /// 消息流式相关配置 SDK 10.9.10
    pub stream_config: Option<MessageStreamConfig>,
    /// 消息更新时间
    pub modify_time: Option<u64>,
    /// 消息更新者账号
    pub modify_account_id: Option<String>,
    /// 消息来源 SDK 10.9.40，默认 Unknown。
    pub message_source: MessageSource,
    /// 发送此消息的客户端类型 SDK 10.9.60，默认 Unknown。
    pub from_client_type: LoginClientType,
}
