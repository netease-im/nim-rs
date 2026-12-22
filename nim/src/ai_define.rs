use crate::*;
native_enum! {
    /// AI 数字人使用的大模型类型。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::AIModelType;
    /// let value = AIModelType::Unknown;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum AIModelType {
        /// 未知
        #[default]
        Unknown = 0,
        /// 通义千问大模型
        Qwen = 1,
        /// 微软 Azure
        Azure = 2,
        /// 私有本地大模型
        Private = 3,
    }
}
/// AI 数字人使用的模型、提示词和生成参数。
///
/// # 示例
///
/// ```
/// use nim::AIModelConfig;
/// let value = AIModelConfig::default();
/// assert!(value.model.is_empty());
/// assert!(value.prompt.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct AIModelConfig {
    /// 具体大模型版本模型名
    pub model: String,
    /// 提示词
    pub prompt: String,
    /// 提示词对应的变量
    pub prompt_keys: Option<Vec<String>>,
    /// 模型最大tokens数量
    pub max_tokens: Option<u32>,
    /// 取值范围(0, 1), 生成时，核采样方法的概率阈值。
    pub top_p: Option<String>,
    /// 取值范围(0, 2), 用于控制随机性和多样性的程度。
    pub temperature: Option<String>,
}
/// AI 数字人的账号资料和模型配置。
///
/// # 示例
///
/// ```
/// use nim::AIUser;
/// let value = AIUser::default();
/// assert!(value.account_id.is_empty());
/// assert!(value.name.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct AIUser {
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
    /// 模型选择
    pub model_type: AIModelType,
    /// 数字人类型 SDK 10.9.50，默认 0。
    pub ai_model_type: i32,
    /// 模型相关配置文件
    pub model_config: AIModelConfig,
}
/// 代理调用大模型时使用的内容安全检测开关和业务标识。
///
/// # 示例
///
/// ```
/// use nim::ProxyAICallAntispamConfig;
/// let value = ProxyAICallAntispamConfig::default();
/// assert!(value.antispam_enabled);
/// assert!(value.antispam_business_id.is_none());
/// ```
#[derive(Clone, Debug)]
pub struct ProxyAICallAntispamConfig {
    /// 指定消息是否需要经过安全通。默认为 true
    pub antispam_enabled: bool,
    /// 指定易盾业务id
    pub antispam_business_id: Option<String>,
}
impl Default for ProxyAICallAntispamConfig {
    fn default() -> Self {
        Self {
            antispam_enabled: true,
            antispam_business_id: Default::default(),
        }
    }
}
/// AI 数字人代理请求参数。SDK 为每次调用生成独立请求 ID，所用方法决定是否流式输出。
///
/// # 示例
///
/// ```
/// use nim::ProxyAIModelCallParams;
/// let value = ProxyAIModelCallParams::default();
/// assert!(value.account_id.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct ProxyAIModelCallParams {
    /// 机器人账号 ID
    pub account_id: String,
    /// 请求大模型的内容
    pub content: AIModelCallContent,
    /// 上下文内容
    pub messages: Option<Vec<AIModelCallMessage>>,
    /// 提示词变量的替换值。若 [`AIUser`] 的 `model_config.prompt` 定义了变量，则该字段必填，客户端不做校验。
    pub prompt_variables: Option<String>,
    /// 请求接口模型相关参数配置， 如果参数不为空，则默认覆盖控制相关配置
    pub model_config_params: Option<AIModelConfigParams>,
    /// 反垃圾配置, 复用消息体里的部分反垃圾字段
    pub antispam_config: Option<ProxyAICallAntispamConfig>,
}
/// 停止透传接口的 AI 流式回复 SDK 10.8.30
///
/// # 示例
///
/// ```
/// use nim::AIModelStreamCallStopParams;
/// let value = AIModelStreamCallStopParams::default();
/// assert!(value.account_id.is_empty());
/// assert!(value.request_id.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct AIModelStreamCallStopParams {
    /// 数字人账号 ID
    pub account_id: String,
    /// 请求 ID
    pub request_id: String,
}
/// 创建用户级 AI Bot 的请求参数
///
/// # 示例
///
/// ```
/// use nim::CreateUserAIBotParams;
/// let value = CreateUserAIBotParams::default();
/// assert!(value.account_id.is_empty());
/// assert!(value.name.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct CreateUserAIBotParams {
    /// Bot 的账号 ID，需全局唯一
    pub account_id: String,
    /// Bot 的昵称
    pub name: String,
    /// Bot 的头像 URL
    pub avatar: Option<String>,
    /// Bot 的个性签名
    pub sign: Option<String>,
    /// 扩展字段，开发者自定义内容
    pub server_extension: Option<String>,
}
/// 创建用户级 AI Bot 的响应结果
///
/// # 示例
///
/// ```
/// use nim::CreateUserAIBotResult;
/// let value = CreateUserAIBotResult::default();
/// assert!(value.token.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct CreateUserAIBotResult {
    /// 该 Bot 的登录密钥
    pub token: String,
}
/// 分页查询用户级 AI Bot 列表的请求参数
///
/// # 示例
///
/// ```
/// use nim::GetUserAIBotListParams;
/// let value = GetUserAIBotListParams::default();
/// assert!(value.page_token.is_none());
/// assert!(value.limit.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct GetUserAIBotListParams {
    /// 分页标记，首次查询不传
    pub page_token: Option<String>,
    /// 每页返回的数量，默认 100
    pub limit: Option<u32>,
}
/// 用户级 AI Bot 的完整账号信息
///
/// # 示例
///
/// ```
/// use nim::UserAIBot;
/// let value = UserAIBot::default();
/// assert!(value.account_id.is_empty());
/// assert!(value.name.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct UserAIBot {
    /// Bot 的账号 ID
    pub account_id: String,
    /// Bot 的昵称
    pub name: Option<String>,
    /// Bot 的头像
    pub avatar: Option<String>,
    /// Bot 的个性签名
    pub sign: Option<String>,
    /// 性别
    pub gender: Option<i32>,
    /// 邮箱
    pub email: Option<String>,
    /// 生日
    pub birthday: Option<String>,
    /// 手机号
    pub mobile: Option<String>,
    /// 扩展字段
    pub server_extension: Option<String>,
    /// 类型
    pub r#type: Option<i32>,
    /// 有效标志
    pub valid_flag: Option<i32>,
    /// 创建时间，Unix 时间戳，单位毫秒
    pub create_time: Option<u64>,
    /// 更新时间，Unix 时间戳，单位毫秒
    pub update_time: Option<u64>,
    /// 所有者 ID，用户级为账号 ID
    pub owner_id: Option<String>,
    /// 登录密钥
    pub token: Option<String>,
}
/// 分页查询用户级 AI Bot 列表的响应结果
///
/// # 示例
///
/// ```
/// use nim::GetUserAIBotListResult;
/// let value = GetUserAIBotListResult::default();
/// assert!(value.bots.is_empty());
/// assert!(!value.has_more);
/// ```
#[derive(Clone, Debug, Default)]
pub struct GetUserAIBotListResult {
    /// Bot 账号信息列表
    pub bots: Vec<UserAIBot>,
    /// 是否还有更多数据，默认 false。
    pub has_more: bool,
    /// 下一页的分页标记
    pub next_token: Option<String>,
}
/// 查询单个用户级 AI Bot 的请求参数
///
/// # 示例
///
/// ```
/// use nim::GetUserAIBotParams;
/// let value = GetUserAIBotParams::default();
/// assert!(value.account_id.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct GetUserAIBotParams {
    /// 需要查询的 Bot 账号 ID
    pub account_id: String,
}
/// 更新用户级 AI Bot 的请求参数
///
/// # 示例
///
/// ```
/// use nim::UpdateUserAIBotParams;
/// let value = UpdateUserAIBotParams::default();
/// assert!(value.account_id.is_empty());
/// assert!(value.name.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct UpdateUserAIBotParams {
    /// 需要更新的 Bot 账号 ID
    pub account_id: String,
    /// 新的昵称
    pub name: Option<String>,
    /// 新的头像 URL
    pub avatar: Option<String>,
    /// 新的个性签名
    pub sign: Option<String>,
    /// 新的扩展字段
    pub server_extension: Option<String>,
}
/// 删除用户级 AI Bot 的请求参数
///
/// # 示例
///
/// ```
/// use nim::DeleteUserAIBotParams;
/// let value = DeleteUserAIBotParams::default();
/// assert!(value.account_id.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct DeleteUserAIBotParams {
    /// 需要删除的 Bot 账号 ID
    pub account_id: String,
}
/// 刷新用户级 AI Bot 登录密钥的请求参数
///
/// # 示例
///
/// ```
/// use nim::RefreshUserAIBotTokenParams;
/// let value = RefreshUserAIBotTokenParams::default();
/// assert!(value.account_id.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct RefreshUserAIBotTokenParams {
    /// 需要刷新登录密钥的 Bot 账号 ID
    pub account_id: String,
}
/// 刷新用户级 AI Bot 登录密钥的响应结果
///
/// # 示例
///
/// ```
/// use nim::RefreshUserAIBotTokenResult;
/// let value = RefreshUserAIBotTokenResult::default();
/// assert!(value.token.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct RefreshUserAIBotTokenResult {
    /// 刷新后的新登录密钥
    pub token: String,
}
/// 二维码绑定用户级 AI Bot 的请求参数
///
/// # 示例
///
/// ```
/// use nim::BindUserAIBotToQrCodeParams;
/// let value = BindUserAIBotToQrCodeParams::default();
/// assert!(value.account_id.is_empty());
/// assert!(value.token.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct BindUserAIBotToQrCodeParams {
    /// 需要绑定的 Bot 账号 ID
    pub account_id: String,
    /// Bot 登录密钥
    pub token: String,
    /// 二维码标识
    pub qr_code: String,
}
native_enum! {
    /// AI 流式消息状态 SDK 10.8.30
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::AIModelStreamCallStatus;
    /// let value = AIModelStreamCallStatus::None;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum AIModelStreamCallStatus {
        /// 非流式状态
        #[default]
        None = 0,
        /// 停止输出
        Stopped = 1,
        /// 输出完成
        Generated = 2,
        /// 服务器异常终止
        Aborted = 3,
    }
}
/// 大模型调用结果，包含请求标识、响应内容和流式输出状态。
///
/// # 示例
///
/// ```
/// assert_eq!(nim::AIModelCallResult::default().code, 200);
/// ```
#[derive(Clone, Debug)]
pub struct AIModelCallResult {
    /// AI 响应的状态码，默认 200。
    pub code: u32,
    /// 数字人的账号 ID
    pub account_id: String,
    /// 本次响应的标识
    pub request_id: String,
    /// 请求 AI 的回复
    pub content: Option<AIModelCallContent>,
    /// 数字人回复内容的引用资源列表 SDK 10.8.30
    pub ai_rags: Option<Vec<AIRAGInfo>>,
    /// 回复的时间戳 SDK 10.8.30，默认 0。
    pub timestamp: i64,
    /// 是否是流式响应，默认 false SDK 10.8.30
    pub ai_stream: bool,
    /// 数字人流式响应状态 SDK 10.8.30，默认 None。
    pub ai_stream_status: AIModelStreamCallStatus,
}
impl Default for AIModelCallResult {
    fn default() -> Self {
        Self {
            code: 200,
            account_id: Default::default(),
            request_id: Default::default(),
            content: Default::default(),
            ai_rags: Default::default(),
            timestamp: Default::default(),
            ai_stream: Default::default(),
            ai_stream_status: Default::default(),
        }
    }
}
/// 透传协议流式分片信息 SDK 10.8.30
///
/// # 示例
///
/// ```
/// use nim::AIModelStreamCallChunk;
/// let value = AIModelStreamCallChunk::default();
/// assert!(value.content.is_empty());
/// assert_eq!(value.chunk_time, 0);
/// ```
#[derive(Clone, Debug, Default)]
pub struct AIModelStreamCallChunk {
    /// 数字人流式回复分片文本
    pub content: String,
    /// 数字人流式回复当前分片时间，默认 0。
    pub chunk_time: i64,
    /// 类型，当前仅支持 0 表示文本，默认 0。
    pub r#type: i32,
    /// 分片序号，从 0 开始，默认 0。
    pub index: u32,
}
/// 流式回复内容 SDK 10.8.30
///
/// # 示例
///
/// ```
/// use nim::AIModelStreamCallContent;
/// let value = AIModelStreamCallContent::default();
/// assert!(value.msg.is_empty());
/// assert_eq!(value.r#type, 0);
/// ```
#[derive(Clone, Debug, Default)]
pub struct AIModelStreamCallContent {
    /// 数字人流式回复分片组装好后的文本
    pub msg: String,
    /// 类型，当前仅支持 0 表示文本，默认 0。
    pub r#type: i32,
    /// 数字人流式回复最近一个分片
    pub last_chunk: AIModelStreamCallChunk,
}
/// 发送透传的 AI 流式消息响应内容 SDK 10.8.30
///
/// # 示例
///
/// ```
/// use nim::AIModelStreamCallResult;
/// let value = AIModelStreamCallResult::default();
/// assert_eq!(value.code, 0);
/// assert!(value.account_id.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct AIModelStreamCallResult {
    /// AI 响应的状态码，默认 0。
    pub code: i32,
    /// 数字人的账号 ID
    pub account_id: String,
    /// 本次响应的标识
    pub request_id: String,
    /// 请求 AI 的回复内容
    pub content: Option<AIModelStreamCallContent>,
    /// 数字人回复内容的引用资源列表
    pub ai_rags: Option<Vec<AIRAGInfo>>,
    /// 分片的时间戳，默认 0。
    pub timestamp: i64,
}
/// AI服务。客户端未初始化时返回 191001。异步请求在关闭时取消等待，丢弃 Future 不会撤销已提交的原生操作。
///
/// # 示例
///
/// ```no_run
/// fn get() -> nim::Result<nim::AIService> {
///     nim::Client::ai_service()
/// }
/// ```
#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct AIService;
