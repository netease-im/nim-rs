//! 登录凭据、重连策略和事件监听回调。

use crate::{
    ConnectQualityInfo, ConnectStatus, DataSyncState, DataSyncType, Error, KickedOfflineDetail,
    LoginClient, LoginClientChange, LoginStatus,
};

/// 动态令牌提供器。SDK 在登录或重连时同步传入账号，返回该账号的令牌。
/// 账号引用只在本次调用中有效。请提前缓存令牌，避免阻塞 SDK 工作线程。
/// 非默认认证下，已注册的提供器返回 `None` 会触发回调失败（191003）。
///
/// # 示例
///
/// ```
/// use nim::{LoginAuthType, LoginOption, TokenProvider};
/// use std::collections::HashMap;
///
/// fn dynamic_login(tokens: HashMap<String, String>) -> LoginOption {
///     let provider: TokenProvider = Box::new(move |account| tokens.get(account).cloned());
///     LoginOption {
///         auth_type: LoginAuthType::DynamicToken,
///         token_provider: Some(provider),
///         ..Default::default()
///     }
/// }
/// # let options = dynamic_login(HashMap::new());
/// # assert_eq!(options.token_provider.unwrap()("unknown"), None);
/// ```
pub type TokenProvider = Box<dyn Fn(&str) -> Option<String> + Send + Sync>;

/// 登录扩展信息提供器。SDK 在登录或重连时同步传入账号，返回业务扩展字符串。
/// 账号引用只在本次调用中有效。请直接读取缓存，避免阻塞 SDK 工作线程。
/// 已注册的提供器返回 `None` 时省略扩展信息，第三方认证会触发回调失败（191003）。
///
/// # 示例
///
/// ```
/// use nim::{LoginExtensionProvider, LoginOption};
///
/// fn with_extension(account: String, extension: String) -> LoginOption {
///     let provider: LoginExtensionProvider = Box::new(move |id| {
///         (id == account).then(|| extension.clone())
///     });
///     LoginOption { login_extension_provider: Some(provider), ..Default::default() }
/// }
/// # let options = with_extension("alice".into(), "example".into());
/// # assert_eq!(options.login_extension_provider.unwrap()("alice").as_deref(), Some("example"));
/// ```
pub type LoginExtensionProvider = TokenProvider;

/// 登录成功后掉线重连时，SDK 工作线程同步传入默认等待时长并读取自定义时长，单位均为毫秒。
/// 请立即返回，勿在回调中休眠。返回值小于 1,000 时，SDK 会再加 0 至 500 毫秒的随机延迟。
///
/// # 示例
///
/// ```
/// use nim::ReconnectDelayProvider;
///
/// let delay: ReconnectDelayProvider = Box::new(|ms| ms.max(2_000));
/// assert_eq!(delay(500), 2_000);
/// assert_eq!(delay(5_000), 5_000);
/// ```
pub type ReconnectDelayProvider = Box<dyn Fn(u32) -> u32 + Send + Sync>;

use crate::RefHandler;
type ClientsHandler = Box<dyn Fn(LoginClientChange, &[LoginClient]) + Send + Sync>;
type DisconnectHandler = Box<dyn Fn(Option<&Error>) + Send + Sync>;
type SyncHandler = Box<dyn Fn(DataSyncType, DataSyncState, Option<&Error>) + Send + Sync>;

/// 服务事件。数据由事件持有，可在接收后跨线程使用。
///
/// ```
/// use nim::LoginEvent;
/// fn matches_event(event: &LoginEvent) -> bool {
///     matches!(event, LoginEvent::LoginStatus(..))
/// }
/// ```
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum LoginEvent {
    /// 登录状态变化时接收新状态。
    LoginStatus(LoginStatus),
    /// 从登录中转为未登录时接收失败原因。参数校验失败请检查 `login` 返回值。
    LoginFailed(Error),
    /// 本端被踢下线时接收详细原因。
    KickedOffline(KickedOfflineDetail),
    /// 接收变更类型及终端列表。刷新时提供其他终端的完整列表，上线或下线时只提供变更项。
    LoginClientChanged(LoginClientChange, Vec<LoginClient>),
}

#[derive(Default)]
pub(crate) struct LoginListener {
    pub(crate) watch_id: Option<u64>,
    pub(crate) on_login_status: Option<Box<dyn Fn(LoginStatus) + Send + Sync>>,
    pub(crate) on_login_failed: Option<RefHandler<Error>>,
    pub(crate) on_kicked_offline: Option<RefHandler<KickedOfflineDetail>>,
    pub(crate) on_login_client_changed: Option<ClientsHandler>,
}

impl LoginListener {
    pub(crate) fn events(tx: crate::event_stream::EventSender<LoginEvent>) -> Self {
        Self {
            watch_id: None,
            on_login_status: forward!(tx, |value| LoginEvent::LoginStatus(value)),
            on_login_failed: forward!(tx, |value| LoginEvent::LoginFailed(value.clone())),
            on_kicked_offline: forward!(tx, |value| LoginEvent::KickedOffline(value.clone())),
            on_login_client_changed: forward!(tx, |value, detail| LoginEvent::LoginClientChanged(
                value,
                detail.to_vec()
            )),
        }
    }
}

/// 服务事件。数据由事件持有，可在接收后跨线程使用。
///
/// ```
/// use nim::LoginDetailEvent;
/// fn matches_event(event: &LoginDetailEvent) -> bool {
///     matches!(event, LoginDetailEvent::ConnectStatus(..))
/// }
/// ```
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum LoginDetailEvent {
    /// 连接状态变化时接收新状态。
    ConnectStatus(ConnectStatus),
    /// 已建立的连接断开时接收可选错误，`None` 表示未提供错误。
    Disconnected(Option<Error>),
    /// 建立连接失败时接收错误。
    ConnectFailed(Error),
    /// 依次接收同步任务类型、阶段和可选错误，`None` 表示未提供错误。
    DataSync(DataSyncType, DataSyncState, Option<Error>),
    /// 接收 QUIC 路径质量变化信息。此事件本身不会改变连接状态。
    ConnectQuality(ConnectQualityInfo),
}

#[derive(Default)]
pub(crate) struct LoginDetailListener {
    pub(crate) on_connect_status: Option<Box<dyn Fn(ConnectStatus) + Send + Sync>>,
    pub(crate) on_disconnected: Option<DisconnectHandler>,
    pub(crate) on_connect_failed: Option<RefHandler<Error>>,
    pub(crate) on_data_sync: Option<SyncHandler>,
    pub(crate) on_connect_quality: Option<RefHandler<ConnectQualityInfo>>,
}

impl LoginDetailListener {
    pub(crate) fn events(tx: crate::event_stream::EventSender<LoginDetailEvent>) -> Self {
        Self {
            on_connect_status: forward!(tx, |value| LoginDetailEvent::ConnectStatus(value)),
            on_disconnected: forward!(tx, |value| LoginDetailEvent::Disconnected(value.cloned())),
            on_connect_failed: forward!(tx, |value| LoginDetailEvent::ConnectFailed(value.clone())),
            on_data_sync: forward!(tx, |value, detail, error| LoginDetailEvent::DataSync(
                value,
                detail,
                error.cloned()
            )),
            on_connect_quality: forward!(tx, |value| LoginDetailEvent::ConnectQuality(
                value.clone()
            )),
        }
    }
}
