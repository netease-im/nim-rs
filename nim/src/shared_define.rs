use crate::*;

/// 调用大模型的请求内容
///
/// # 示例
///
/// ```
/// use nim::AIModelCallContent;
/// let value = AIModelCallContent::default();
/// assert!(value.msg.is_empty());
/// assert_eq!(value.r#type, 0);
/// ```
#[derive(Clone, Debug, Default)]
pub struct AIModelCallContent {
    /// 请求/响应的文本内容
    pub msg: String,
    /// 类型, 暂时只有 0, 代表文本, 预留扩展能力，默认 0。
    pub r#type: i32,
}
native_enum! {
    /// 模型对话中的消息角色，区分系统、用户和助手。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::AIModelRoleType;
    /// let value = AIModelRoleType::System;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum AIModelRoleType {
        /// 系统
        #[default]
        System = 0,
        /// 用户
        User = 1,
        /// 助手
        Assistant = 2,
    }
}
/// 传给大模型的一条上下文消息，包含角色和消息内容。
///
/// # 示例
///
/// ```
/// use nim::AIModelCallMessage;
/// let value = AIModelCallMessage::default();
/// assert_eq!(value.role, nim::AIModelRoleType::System);
/// assert!(value.msg.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct AIModelCallMessage {
    /// 上下文内容的角色
    pub role: AIModelRoleType,
    /// 上下文的内容
    pub msg: String,
    /// 类型, 暂时只有 0, 代表文本, 预留扩展能力，默认 0。
    pub r#type: i32,
}
/// 单次模型调用的提示词、输出长度和采样参数。
///
/// # 示例
///
/// ```
/// use nim::AIModelConfigParams;
/// let value = AIModelConfigParams::default();
/// assert!(value.prompt.is_none());
/// assert!(value.max_tokens.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct AIModelConfigParams {
    /// 提示词
    pub prompt: Option<String>,
    /// 模型最大 tokens 数量
    pub max_tokens: Option<i32>,
    /// 取值范围 (0, 1), 生成时, 核采样方法的概率阈值。
    pub top_p: Option<f64>,
    /// 取值范围 (0, 2), 用于控制随机性和多样性的程度。
    pub temperature: Option<f64>,
}
/// 发送消息时指定的 AI 数字人、对话上下文和模型调用参数。
///
/// # 示例
///
/// ```
/// use nim::MessageAIConfigParams;
/// let value = MessageAIConfigParams::default();
/// assert!(value.account_id.is_empty());
/// assert!(!value.ai_stream);
/// ```
#[derive(Clone, Debug, Default)]
pub struct MessageAIConfigParams {
    /// 数字人账号信息
    pub account_id: String,
    /// 是否是流式响应，默认 false SDK 10.8.30
    pub ai_stream: bool,
    /// 请求大模型的内容
    pub content: Option<AIModelCallContent>,
    /// 上下文内容
    pub messages: Option<Vec<AIModelCallMessage>>,
    /// 提示词变量占位符替换
    pub prompt_variables: Option<String>,
    /// 请求接口模型相关参数配置, 如果参数不为空, 则默认覆盖控制相关配置
    pub model_config_params: Option<AIModelConfigParams>,
}
/// 群组定向消息数据结构 SDK 10.4.0
///
/// # 示例
///
/// ```
/// use nim::MessageTargetConfig;
/// let value = MessageTargetConfig::default();
/// assert!(value.inclusive);
/// assert!(value.receiver_ids.is_empty());
/// ```
#[derive(Clone, Debug)]
pub struct MessageTargetConfig {
    /// 为 true 时表示消息发送到群组中 receiverIds 对应的成员，为 false 时表示消息发送到群组中排除 receiverIds 以外的所有成员，默认 true。
    pub inclusive: bool,
    /// 接收者 ID 列表
    pub receiver_ids: Vec<String>,
    /// 新成员是否可以查看该定向消息，默认 false。
    pub new_member_visible: bool,
}
impl Default for MessageTargetConfig {
    fn default() -> Self {
        Self {
            inclusive: true,
            receiver_ids: Default::default(),
            new_member_visible: Default::default(),
        }
    }
}
/// 发送即时消息时使用的消息属性、投递范围、推送和内容安全配置。
///
/// # 示例
///
/// ```
/// use nim::SendMessageParams;
/// let value = SendMessageParams::default();
/// assert!(!value.client_antispam_enabled);
/// assert!(value.client_antispam_replace.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct SendMessageParams {
    /// 消息相关配置
    pub message_config: MessageConfig,
    /// 路由抄送相关配置
    pub route_config: MessageRouteConfig,
    /// 推送相关配置
    pub push_config: MessagePushConfig,
    /// 反垃圾相关配置
    pub antispam_config: MessageAntispamConfig,
    /// 机器人相关配置
    pub robot_config: MessageRobotConfig,
    /// 是否启用本地反垃圾，默认 false。
    pub client_antispam_enabled: bool,
    /// 本地反垃圾命中后替换的文本
    pub client_antispam_replace: String,
    /// 请求大模型的相关参数
    pub ai_config: Option<MessageAIConfigParams>,
    /// 用以控制在发送群组消息时，消息是否发送给指定的群组成员
    pub target_config: Option<MessageTargetConfig>,
}
native_enum! {
    /// 客户端命中敏感词后执行的处理方式。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::ClientAntispamOperateType;
    /// let value = ClientAntispamOperateType::None;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum ClientAntispamOperateType {
        /// 无操作
        #[default]
        None = 0,
        /// 本地替换
        Replace = 1,
        /// 本地屏蔽
        ClientShield = 2,
        /// 服务器屏蔽
        ServerShield = 3,
    }
}
/// 客户端内容安全检测的处理结果及处理后的文本。
///
/// # 示例
///
/// ```
/// use nim::ClientAntispamResult;
/// let value = ClientAntispamResult::default();
/// assert_eq!(value.operate_type, nim::ClientAntispamOperateType::None);
/// assert!(value.replaced_text.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct ClientAntispamResult {
    /// 客户端反垃圾文本命中后操作类型，默认 None。
    pub operate_type: ClientAntispamOperateType,
    /// 处理后的文本内容
    pub replaced_text: String,
}
/// 发送消息后返回的消息及客户端和服务端内容安全检测结果。
///
/// # 示例
///
/// ```
/// use nim::SendMessageResult;
/// let value = SendMessageResult::default();
/// assert!(value.antispam_result.is_none());
/// assert!(value.client_antispam_result.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct SendMessageResult {
    /// 发送成功后的消息体
    pub message: Message,
    /// 反垃圾返回的结果
    pub antispam_result: Option<String>,
    /// 客户端本地反垃圾结果
    pub client_antispam_result: Option<ClientAntispamResult>,
}
native_enum! {
    /// 按时间向前或向后查询数据的方向。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::QueryDirection;
    /// let value = QueryDirection::Desc;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum QueryDirection {
        /// 按时间降序查询
        #[default]
        Desc = 0,
        /// 按时间升序查询
        Asc = 1,
    }
}
native_enum! {
    /// 查询结果的升序或降序排列方式。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::SortOrder;
    /// let value = SortOrder::Desc;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum SortOrder {
        /// 按时间降序排序
        #[default]
        Desc = 0,
        /// 按时间升序排序
        Asc = 1,
    }
}
native_enum! {
    /// 搜索关键字匹配条件 SDK 10.7.0
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::SearchKeywordMathType;
    /// let value = SearchKeywordMathType::Or;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum SearchKeywordMathType {
        /// 或
        #[default]
        Or = 0,
        /// 与
        And = 1,
    }
}
native_enum! {
    /// 群组类型，区分高级群和超大群。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::TeamType;
    /// let value = TeamType::Invalid;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum TeamType {
        /// 无效
        #[default]
        Invalid = 0,
        /// 高级群
        Normal = 1,
        /// 超大群
        Super = 2,
    }
}
/// 指定内容安全检测使用的业务标识。
///
/// # 示例
///
/// ```
/// use nim::AntispamConfig;
/// let value = AntispamConfig::default();
/// assert!(value.antispam_business_id.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct AntispamConfig {
    /// 易盾业务 ID
    pub antispam_business_id: String,
}
/// 好友获群申请附言历史 SDK 10.9.60
///
/// # 示例
///
/// ```
/// use nim::Postscript;
/// let value = Postscript::default();
/// assert!(value.from_account.is_empty());
/// assert_eq!(value.time, 0);
/// ```
#[derive(Clone, Debug, Default)]
pub struct Postscript {
    /// 产生附言的账号
    pub from_account: String,
    /// 附言产生的时间，默认 0。
    pub time: u64,
    /// 附言内容
    pub content: String,
}
/// 用户公开资料及资料的创建、更新时间。
///
/// # 示例
///
/// ```
/// use nim::User;
/// let value = User::default();
/// assert!(value.account_id.is_empty());
/// assert!(value.name.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct User {
    /// 账号 ID
    pub account_id: String,
    /// 用户昵称
    pub name: Option<String>,
    /// 用户头像
    pub avatar: Option<String>,
    /// 用户签名
    pub sign: Option<String>,
    /// 用户邮箱
    pub email: Option<String>,
    /// 用户生日
    pub birthday: Option<String>,
    /// 用户手机号
    pub mobile: Option<String>,
    /// 用户性别
    pub gender: Option<u32>,
    /// 用户扩展字段
    pub server_extension: Option<String>,
    /// 用户资料创建时间，默认 0。
    pub create_time: u64,
    /// 用户资料更新时间，默认 0。
    pub update_time: u64,
}
/// 聊天室空间消息使用的三维坐标。
///
/// # 示例
///
/// ```
/// use nim::LocationInfo;
/// let value = LocationInfo::default();
/// assert!(value.x.is_none());
/// assert!(value.y.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct LocationInfo {
    /// 空间坐标 X
    pub x: Option<f64>,
    /// 空间坐标 Y
    pub y: Option<f64>,
    /// 空间坐标 Z
    pub z: Option<f64>,
}
/// 进入聊天室时设置的空间坐标和消息订阅距离。
///
/// # 示例
///
/// ```
/// use nim::ChatroomLocationConfig;
/// let value = ChatroomLocationConfig::default();
/// assert!(value.distance.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct ChatroomLocationConfig {
    /// 空间坐标信息
    pub location_info: LocationInfo,
    /// 订阅的消息的距离
    pub distance: Option<f64>,
}
/// 聊天室基本资料、在线人数及房间管理状态。
///
/// # 示例
///
/// ```
/// use nim::ChatroomInfo;
/// let value = ChatroomInfo::default();
/// assert!(value.room_id.is_empty());
/// assert!(value.room_name.is_empty());
/// ```
#[derive(Clone, Debug)]
pub struct ChatroomInfo {
    /// 聊天室 ID
    pub room_id: String,
    /// 聊天室名称
    pub room_name: String,
    /// 聊天室公告
    pub announcement: String,
    /// 视频直播拉流地址
    pub live_url: String,
    /// 聊天室是否有效，默认 true。
    pub is_valid_room: bool,
    /// 聊天室扩展字段
    pub server_extension: String,
    /// 聊天室队列操作权限模式，默认 Any。
    pub queue_level_mode: ChatroomQueueLevelMode,
    /// 聊天室创建者账号 ID
    pub creator_account_id: String,
    /// 聊天室当前在线用户数量，默认 0。
    pub online_user_count: u32,
    /// 聊天室禁言状态，默认 false。
    pub chat_banned: bool,
}
impl Default for ChatroomInfo {
    fn default() -> Self {
        Self {
            room_id: Default::default(),
            room_name: Default::default(),
            announcement: Default::default(),
            live_url: Default::default(),
            is_valid_room: true,
            server_extension: Default::default(),
            queue_level_mode: Default::default(),
            creator_account_id: Default::default(),
            online_user_count: Default::default(),
            chat_banned: Default::default(),
        }
    }
}
