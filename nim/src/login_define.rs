//! 登录服务、认证选项、终端信息与状态。

use crate::{LoginExtensionProvider, RouteConfig, TokenProvider};

/// 默认登录超时时长，单位为毫秒。
///
/// # 示例
///
/// ```
/// use nim::{LoginOption, DEFAULT_LOGIN_TIMEOUT};
///
/// assert_eq!(LoginOption::default().timeout, u64::from(DEFAULT_LOGIN_TIMEOUT));
/// ```
pub const DEFAULT_LOGIN_TIMEOUT: u32 = 60_000;

/// 当前客户端的登录服务。初始化后通过 [`Client::login_service`](crate::Client::login_service) 获取。
///
/// 复制服务不会新建连接。客户端未初始化时返回 `ErrorCode::Misuse`（191001）。
///
/// 在应用任务中等待异步方法。SDK 回调中轮询异步方法，或回调中同步访问
/// 正忙的客户端，会返回 `ErrorCode::IllegalState`（190002）。
/// 客户端关闭时，等待中的请求可能收到 `ErrorCode::Cancelled`（191002）。
/// 丢弃已提交请求的 Future 只放弃接收结果，原生操作仍可继续。
///
/// # 示例
///
/// ```no_run
/// use nim::{Client, LoginOption};
///
/// async fn sign_in(account: &str, token: &str) -> nim::Result<()> {
///     // Get the service after Client::init succeeds.
///     let service = Client::login_service()?;
///     service.login(account, token, LoginOption::default()).await
/// }
/// ```
#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct LoginService;

/// [`LoginService::login`] 的登录选项，默认使用静态令牌和完整同步。
/// SDK 可能在登录成功后继续持有提供器，用于后续自动重连。
///
/// # 示例
///
/// ```
/// use nim::{DataSyncLevel, LoginOption};
///
/// let options = LoginOption {
///     retry_count: 0,
///     timeout: 30_000,
///     sync_level: DataSyncLevel::Basic,
///     ..Default::default()
/// };
/// assert_eq!(options.auth_type, nim::LoginAuthType::Default);
/// ```
pub struct LoginOption {
    /// 首次登录失败后的重试次数上限，默认 3 次。登录成功后的自动重连单独处理。
    pub retry_count: u32,
    /// 登录超时，默认 60,000 毫秒。小于初始化选项的 `link_timeout` 时取后者。
    pub timeout: u64,
    /// 是否强制按主动登录处理，默认 `true`。`false` 时 SDK 仍可能根据本地记录发起主动登录。
    pub force_mode: bool,
    /// 认证方式，默认 `LoginAuthType::Default`。
    pub auth_type: LoginAuthType,
    /// 非默认认证时按账号获取令牌，返回值覆盖传给 `login` 的令牌。默认 `None`。
    pub token_provider: Option<TokenProvider>,
    /// 按账号提供登录扩展信息，默认 `None`。
    pub login_extension_provider: Option<LoginExtensionProvider>,
    /// 登录后的数据同步范围，默认 `DataSyncLevel::Full`。
    pub sync_level: DataSyncLevel,
    /// 登录事件抄送配置，默认开启且未指定路由环境。需在控制台开通抄送。
    pub route_config: RouteConfig,
    /// 是否以 AI Bot 身份登录。0 表示普通账号（默认），1 表示 AI Bot。
    pub ai_bot: u32,
}
impl Default for LoginOption {
    fn default() -> Self {
        Self {
            retry_count: 3,
            timeout: DEFAULT_LOGIN_TIMEOUT.into(),
            force_mode: true,
            auth_type: LoginAuthType::Default,
            token_provider: None,
            login_extension_provider: None,
            sync_level: DataSyncLevel::Full,
            route_config: Default::default(),
            ai_bot: 0,
        }
    }
}

/// 一个已登录终端的快照。可通过 [`LoginService::get_login_clients`] 查询其他终端。
///
/// # 示例
///
/// ```
/// use nim::{LoginClient, LoginClientType};
///
/// fn is_android_or_ios(client: &LoginClient) -> bool {
///     matches!(client.r#type, LoginClientType::Android | LoginClientType::Ios)
/// }
/// # let client = LoginClient { r#type: LoginClientType::Android, ..Default::default() };
/// # assert!(is_android_or_ios(&client));
/// ```
#[derive(Clone, Debug, Default)]
pub struct LoginClient {
    /// 终端平台类型，默认为未知。使用 `client.r#type` 读取。
    pub r#type: LoginClientType,
    /// 终端操作系统信息，默认为空字符串。
    pub os: String,
    /// 本次登录的时间戳，单位为毫秒，默认为 0。
    pub timestamp: u64,
    /// 终端自行设置的标签，默认为空字符串。
    pub custom_tag: String,
    /// 业务自定义的终端类型，默认为 0。
    pub custom_client_type: u32,
    /// 终端 ID，默认为空字符串。调用 [`LoginService::kick_offline`] 时用于指定目标终端。
    pub client_id: String,
    /// 终端的外网 IP 地址，默认为空字符串。
    pub client_ip: String,
}

/// 本端被踢下线时收到的原因及相关终端信息。
///
/// # 示例
///
/// ```
/// use nim::{KickedOfflineDetail, KickedOfflineReason};
///
/// fn show_reason(detail: &KickedOfflineDetail) -> &str {
///     match detail.reason {
///         KickedOfflineReason::ClientExclusive => "Signed in on another device",
///         _ => &detail.reason_desc,
///     }
/// }
/// # let detail = KickedOfflineDetail::default();
/// # assert_eq!(show_reason(&detail), "Signed in on another device");
/// ```
#[derive(Clone, Debug, Default)]
pub struct KickedOfflineDetail {
    /// 被踢下线的原因，默认为多端登录互踢。
    pub reason: KickedOfflineReason,
    /// 服务端返回的原因说明，默认为空字符串。
    pub reason_desc: String,
    /// 踢下线通知中的终端平台类型，默认为未知。
    pub client_type: LoginClientType,
    /// 踢下线通知中的自定义终端类型，默认为 0。
    pub custom_client_type: u32,
}

/// 一个登录后数据同步任务的状态快照。
///
/// # 示例
///
/// ```
/// use nim::{DataSyncDetail, DataSyncState};
///
/// fn still_syncing(tasks: &[DataSyncDetail]) -> bool {
///     tasks.iter().any(|task| task.state == DataSyncState::Syncing)
/// }
/// # let task = DataSyncDetail { state: DataSyncState::Syncing, ..Default::default() };
/// # assert!(still_syncing(&[task]));
/// ```
#[derive(Clone, Debug, Default)]
pub struct DataSyncDetail {
    /// 同步任务类型，包括主数据（默认）、群成员和超大群成员。
    pub r#type: DataSyncType,
    /// 当前任务的同步阶段，默认为等待同步。
    pub state: DataSyncState,
}

/// QUIC 路径探测报告。探测失败时，仍应依据断线事件判断连接是否断开。
///
/// # 示例
///
/// ```
/// use nim::{ConnectQuality, ConnectQualityInfo};
///
/// fn is_probing(info: &ConnectQualityInfo) -> bool {
///     info.state == ConnectQuality::Poor && info.probe_count > 0
/// }
/// # let probe = ConnectQualityInfo { state: ConnectQuality::Poor, probe_count: 1, ..Default::default() };
/// # assert!(is_probing(&probe));
/// ```
#[derive(Clone, Debug, Default)]
pub struct ConnectQualityInfo {
    /// 当前路径质量，包括未知（默认）、可用、探测中或探测失败。
    pub state: ConnectQuality,
    /// 引起质量变化的原因，例如网络切换或探测超时。默认为未知。
    pub reason: ConnectQualityReason,
    /// 本轮已发送的探测次数，默认为 0。
    pub probe_count: u32,
    /// 本轮探测的超时时长，单位为毫秒。默认为 0，表示底层未提供。
    pub timeout: u32,
}

/// 登录认证方式，通过 [`LoginOption::auth_type`] 指定。
///
/// # 示例
///
/// ```
/// use nim::{LoginAuthType, LoginOption};
///
/// assert_eq!(LoginOption::default().auth_type, LoginAuthType::Default);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum LoginAuthType {
    /// 使用传给 [`LoginService::login`] 的静态令牌（默认）。
    #[default]
    Default = 0,
    /// 动态令牌认证，可通过 [`LoginOption::token_provider`] 在重连时提供新令牌。
    DynamicToken = 1,
    /// 第三方认证，可通过 [`LoginOption::login_extension_provider`] 提供扩展参数。
    ThirdParty = 2,
}

/// 登录后要同步的数据范围，通过 [`LoginOption::sync_level`] 指定。
///
/// # 示例
///
/// ```
/// use nim::{DataSyncLevel, LoginOption};
///
/// let options = LoginOption { sync_level: DataSyncLevel::Basic, ..Default::default() };
/// assert_eq!(options.sync_level, DataSyncLevel::Basic);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum DataSyncLevel {
    /// 同步全部数据（默认）。
    Full = 0,
    /// 只同步基础数据。
    Basic = 1,
}

/// 登录的业务类型。与 [`LoginAuthType`] 指定的身份认证方式相互独立。
///
/// # 示例
///
/// ```
/// use nim::LoginType;
///
/// fn includes_im(kind: LoginType) -> bool {
///     matches!(kind, LoginType::Im | LoginType::ImAndQChat)
/// }
///
/// assert!(includes_im(LoginType::ImAndQChat));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum LoginType {
    /// IM 业务登录。
    Im = 1,
    /// QChat 业务登录。
    QChat = 2,
    /// IM 和 QChat 融合登录。
    ImAndQChat = 3,
}

native_enum! {
    /// 登录终端所属的平台，见 [`LoginClient`]。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::LoginClientType;
    ///
    /// let platform = LoginClientType::from(64);
    /// assert_eq!(platform, LoginClientType::MacOs);
    /// ```
    pub enum LoginClientType {
        /// 未知类型。
        #[default]
        Unknown = 0,
        /// Android。
        Android = 1,
        /// iOS。
        Ios = 2,
        /// PC。
        Pc = 4,
        /// Windows Phone。
        WinPhone = 8,
        /// WEB。
        Web = 16,
        /// REST API。
        Restful = 32,
        /// macOS。
        MacOs = 64,
        /// HarmonyOS。
        HarmonyOs = 65,
    }
}

native_enum! {
    /// 账号登录状态。连接已建立时，身份认证仍可能尚未完成。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::LoginStatus;
    ///
    /// assert_eq!(LoginStatus::from(1), LoginStatus::LoggedIn);
    /// // Unknown states retain their original numeric values.
    /// assert_eq!(i32::from(LoginStatus::from(999)), 999);
    /// ```
    pub enum LoginStatus {
        /// 未登录，初始状态、退出登录或停止重试后进入此状态。
        #[default]
        LoggedOut = 0,
        /// 账号已登录，数据同步可能仍在进行。
        LoggedIn = 1,
        /// 登录请求正在处理中。
        LoggingIn = 2,
        /// 当前未登录，SDK 正在等待重试或重新连接。
        Reconnecting = 3,
    }
}

native_enum! {
    /// 本端被踢下线的原因，见 [`KickedOfflineDetail`]。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::KickedOfflineReason;
    ///
    /// let reason = KickedOfflineReason::from(2);
    /// assert_eq!(reason, KickedOfflineReason::Server);
    /// ```
    pub enum KickedOfflineReason {
        /// 多端登录互踢。
        #[default]
        ClientExclusive = 1,
        /// 被服务器踢下线。
        Server = 2,
        /// 被客户端踢下线。
        Client = 3,
    }
}

native_enum! {
    /// 同一账号的其他终端发生的变化，见 [`crate::LoginEvent::LoginClientChanged`]。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::LoginClientChange;
    ///
    /// fn replaces_device_list(change: LoginClientChange) -> bool {
    ///     change == LoginClientChange::List
    /// }
    ///
    /// assert!(!replaces_device_list(LoginClientChange::Login));
    /// ```
    pub enum LoginClientChange {
        /// 端列表刷新。
        #[default]
        List = 1,
        /// 端登录。
        Login = 2,
        /// 端登出。
        Logout = 3,
    }
}

native_enum! {
    /// 客户端与 IM 服务器的连接状态，见 [`LoginService::get_connect_status`]。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::ConnectStatus;
    ///
    /// let status = ConnectStatus::from(3);
    /// assert_eq!(status, ConnectStatus::Waiting);
    /// ```
    pub enum ConnectStatus {
        /// 未连接。
        #[default]
        Disconnected = 0,
        /// 已连接。
        Connected = 1,
        /// 连接中。
        Connecting = 2,
        /// 等待重连。
        Waiting = 3,
    }
}

native_enum! {
    /// QUIC 路径质量，见 [`ConnectQualityInfo`]。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::ConnectQuality;
    ///
    /// let quality = ConnectQuality::from(2);
    /// assert_eq!(quality, ConnectQuality::Poor);
    /// ```
    pub enum ConnectQuality {
        /// 未知连接质量。
        #[default]
        Unknown = 0,
        /// 连接路径可用，或 QUIC 路径探测后已经恢复。
        Good = 1,
        /// QUIC 路径质量变差，正在探测可用路径，连接尚未确认断开。
        Poor = 2,
        /// QUIC 路径探测失败，是否断线以 [`crate::LoginDetailEvent::Disconnected`] 为准。
        Failed = 3,
    }
}

native_enum! {
    /// QUIC 路径质量发生变化的原因。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::ConnectQualityReason;
    ///
    /// let reason = ConnectQualityReason::from(5);
    /// assert_eq!(reason, ConnectQualityReason::ProbeTimeout);
    /// ```
    pub enum ConnectQualityReason {
        /// 未知原因。
        #[default]
        Unknown = 0,
        /// 系统网络类型变化触发探测。
        NetworkChange = 1,
        /// QUIC 重传/丢包触发探测。
        Retransmission = 2,
        /// UDP 发包失败触发探测。
        UdpSendFailed = 3,
        /// 新路径收到有效包，连接恢复。
        PacketAccepted = 4,
        /// 路径探测超时。
        ProbeTimeout = 5,
    }
}

native_enum! {
    /// 登录后的同步任务类型，见 [`DataSyncDetail`]。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::DataSyncType;
    ///
    /// let kind = DataSyncType::from(1);
    /// assert_eq!(kind, DataSyncType::Main);
    /// ```
    pub enum DataSyncType {
        /// 同步主数据。
        #[default]
        Main = 1,
        /// 同步群组成员。
        TeamMember = 2,
        /// 同步超大群组成员。
        SuperTeamMember = 3,
    }
}

native_enum! {
    /// 单个同步任务的阶段。同步结果还需检查 [`crate::LoginDetailEvent::DataSync`] 的错误参数。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::DataSyncState;
    ///
    /// let state = DataSyncState::from(3);
    /// assert_eq!(state, DataSyncState::Completed);
    /// ```
    pub enum DataSyncState {
        /// 等待同步。
        #[default]
        Waiting = 1,
        /// 正在同步。
        Syncing = 2,
        /// 同步流程已结束。
        Completed = 3,
    }
}
