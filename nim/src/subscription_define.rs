//! 用户状态订阅、查询和自定义发布的参数与结果。
use crate::LoginClientType;

/// 当前客户端的用户状态订阅服务。初始化后可注册事件监听，登录后可操作订阅。
/// 客户端未初始化时返回 191001。SDK 回调中执行异步请求返回 190002。
/// 客户端关闭时，等待中的请求可能收到 191002。丢弃 Future 仅放弃结果，不撤销服务器操作。
///
/// # 示例
///
/// ```no_run
/// use nim::{Client, SubscriptionService};
///
/// fn subscriptions() -> nim::Result<SubscriptionService> {
///     Client::subscription_service()
/// }
/// ```
#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct SubscriptionService;

/// 订阅和自定义状态的默认有效期，单位为秒。
///
/// # 示例
///
/// ```
/// use nim::{SubscribeUserStatusOption, DEFAULT_SUBSCRIBE_DURATION};
///
/// assert_eq!(SubscribeUserStatusOption::default().duration, DEFAULT_SUBSCRIBE_DURATION);
/// ```
pub const DEFAULT_SUBSCRIBE_DURATION: u32 = 60;

/// 内置用户状态。在 [`UserStatus::status_type`] 中也可能收到业务自定义的整数。
///
/// # 示例
///
/// ```
/// use nim::{UserStatus, UserStatusType};
///
/// let status = UserStatus { status_type: 1, ..Default::default() };
/// assert_eq!(status.status_type, UserStatusType::Login as u32);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum UserStatusType {
    /// 未知状态。
    #[default]
    Unknown = 0,
    /// 用户登录。
    Login = 1,
    /// 用户登出。
    Logout = 2,
    /// 连接断开。
    Disconnect = 3,
}

/// [`SubscriptionService::subscribe_user_status`] 的订阅选项。到期后需重新订阅。
///
/// # 示例
///
/// ```
/// use nim::SubscribeUserStatusOption;
///
/// let option = SubscribeUserStatusOption {
///     account_ids: vec!["alice".into()],
///     duration: 3600,
///     ..Default::default()
/// };
/// assert!(!option.immediate_sync);
/// ```
#[derive(Clone, Debug)]
pub struct SubscribeUserStatusOption {
    /// 订阅的账号，单次 1 至 100 个，不得含有空账号。默认为空，需显式设置。
    pub account_ids: Vec<String>,
    /// 有效期，60 至 2592000 秒，默认 60 秒。重复订阅会覆盖之前的时长。
    pub duration: u32,
    /// 是否立即同步当前状态，默认关闭。30 秒内重复订阅会忽略此值。
    pub immediate_sync: bool,
}

impl Default for SubscribeUserStatusOption {
    fn default() -> Self {
        Self {
            account_ids: Vec::new(),
            duration: DEFAULT_SUBSCRIBE_DURATION,
            immediate_sync: false,
        }
    }
}

/// [`SubscriptionService::unsubscribe_user_status`] 的取消选项。使用默认值会取消全部订阅。
///
/// # 示例
///
/// ```
/// use nim::UnsubscribeUserStatusOption;
///
/// let option = UnsubscribeUserStatusOption { account_ids: vec!["alice".into()] };
/// assert_eq!(option.account_ids.len(), 1);
/// ```
#[derive(Clone, Debug, Default)]
pub struct UnsubscribeUserStatusOption {
    /// 当前 SDK 单次支持取消 1 至 99 个非空账号。空列表（默认）表示取消全部。
    pub account_ids: Vec<String>,
}

/// [`SubscriptionService::publish_custom_user_status`] 的发布参数。
///
/// # 示例
///
/// ```
/// use nim::CustomUserStatusParams;
///
/// let params = CustomUserStatusParams {
///     status_type: 10001,
///     extension: Some("away".into()),
///     ..Default::default()
/// };
/// assert!(params.online_only);
/// assert!(!params.multi_sync);
/// ```
#[derive(Clone, Debug)]
pub struct CustomUserStatusParams {
    /// 自定义状态值。按 SDK 约定使用大于 10000 的值。默认 0 无效。
    pub status_type: u32,
    /// 有效期，60 至 604800 秒，默认 60 秒。
    pub duration: u32,
    /// 业务扩展字符串，默认不传。
    pub extension: Option<String>,
    /// 是否仅广播给在线订阅者，默认开启。
    pub online_only: bool,
    /// 是否同步给同账号的其他终端，默认关闭。
    pub multi_sync: bool,
}

impl Default for CustomUserStatusParams {
    fn default() -> Self {
        Self {
            status_type: 0,
            duration: DEFAULT_SUBSCRIBE_DURATION,
            extension: None,
            online_only: true,
            multi_sync: false,
        }
    }
}

/// 发布成功后返回的事件标识和时间。
///
/// # 示例
///
/// ```
/// use nim::CustomUserStatusPublishResult;
///
/// let result = CustomUserStatusPublishResult {
///     unique_id: "local-id".into(),
///     server_id: "server-id".into(),
///     publish_time: 1_700_000_000_000,
/// };
/// assert_eq!(result.server_id, "server-id");
/// ```
#[derive(Clone, Debug)]
pub struct CustomUserStatusPublishResult {
    /// 发布端生成的事件唯一 ID。
    pub unique_id: String,
    /// 服务端生成的事件 ID。
    pub server_id: String,
    /// 服务器发布时间戳，单位为毫秒。
    pub publish_time: i64,
}

/// 当前用户订阅的账号及订阅有效期。
///
/// # 示例
///
/// ```
/// use nim::UserStatusSubscribeResult;
///
/// let record = UserStatusSubscribeResult {
///     account_id: "alice".into(),
///     duration: 60,
///     subscribe_time: 1_700_000_000_000,
/// };
/// assert_eq!(record.duration, 60);
/// ```
#[derive(Clone, Debug)]
pub struct UserStatusSubscribeResult {
    /// 被订阅的账号。
    pub account_id: String,
    /// 订阅有效期，单位为秒。
    pub duration: u32,
    /// 订阅时间戳，单位为毫秒。
    pub subscribe_time: i64,
}

/// [`SubscribeEvent`](crate::SubscribeEvent) 收到的一条用户状态事件。
///
/// # 示例
///
/// ```
/// use nim::UserStatus;
///
/// let status = UserStatus {
///     account_id: "alice".into(),
///     status_type: 10001,
///     extension: Some("away".into()),
///     ..Default::default()
/// };
/// assert_eq!(status.extension.as_deref(), Some("away"));
/// ```
#[derive(Clone, Debug, Default)]
pub struct UserStatus {
    /// 状态所属账号。
    pub account_id: String,
    /// 内置值见 [`UserStatusType`]，自定义和未知值原样返回，默认 0 表示未知。
    pub status_type: u32,
    /// 发布状态的终端类型，默认为未知。
    pub client_type: LoginClientType,
    /// 服务端发布时间戳，单位为毫秒。0 表示未知。
    pub publish_time: i64,
    /// 自定义事件的唯一 ID，同一 ID 表示同一事件。未提供时为 `None`。
    pub unique_id: Option<String>,
    /// 事件有效期，单位为秒。未提供时为 `None`。
    pub duration: Option<u32>,
    /// 用户发布时设置的扩展信息。未提供时为 `None`。
    pub extension: Option<String>,
    /// 服务端提供的保留状态配置，原始 JSON 数组字符串。未提供时为 `None`。
    pub server_extension: Option<String>,
}
