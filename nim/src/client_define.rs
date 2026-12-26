//! IM 客户端及初始化配置。

use crate::RouteConfig;

/// 单个日志文件的默认大小上限，单位为字节（50 MiB）。
///
/// # 示例
///
/// ```
/// use nim::{BasicOption, DEFAULT_LOG_MAX_SIZE};
///
/// assert_eq!(BasicOption::default().log_max_size, DEFAULT_LOG_MAX_SIZE);
/// ```
pub const DEFAULT_LOG_MAX_SIZE: u32 = 50 * 1024 * 1024;

/// 日志默认保留天数（30 天）。
///
/// # 示例
///
/// ```
/// use nim::{BasicOption, DEFAULT_LOG_RESERVE_DAYS};
///
/// assert_eq!(BasicOption::default().log_reserve_days, DEFAULT_LOG_RESERVE_DAYS);
/// ```
pub const DEFAULT_LOG_RESERVE_DAYS: u32 = 30;

/// 默认连接超时，单位为毫秒（5 秒）。
///
/// # 示例
///
/// ```
/// use nim::DEFAULT_LINK_TIMEOUT;
/// use std::time::Duration;
///
/// assert_eq!(Duration::from_millis(DEFAULT_LINK_TIMEOUT), Duration::from_secs(5));
/// ```
pub const DEFAULT_LINK_TIMEOUT: u64 = 5_000;

/// 默认协议请求超时，单位为毫秒（30 秒）。
///
/// # 示例
///
/// ```
/// use nim::{LinkOption, DEFAULT_PROTOCOL_TIMEOUT};
///
/// assert_eq!(LinkOption::default().protocol_timeout, DEFAULT_PROTOCOL_TIMEOUT);
/// ```
pub const DEFAULT_PROTOCOL_TIMEOUT: u64 = 30_000;

/// NOS 默认上传分片大小，单位为字节（4 MiB）。
///
/// # 示例
///
/// ```
/// use nim::{PrivateServerOption, DEFAULT_UPLOAD_PART_SIZE};
///
/// let server = PrivateServerOption::default();
/// assert_eq!(server.nos_max_upload_part_size, DEFAULT_UPLOAD_PART_SIZE);
/// ```
pub const DEFAULT_UPLOAD_PART_SIZE: u64 = 4 * 1024 * 1024;

/// 进程级 IM 客户端入口。通过关联函数管理客户端和获取服务。
///
/// 先调用 [`Self::init`] 初始化，再通过 [`Self::login_service`] 等方法获取服务。
/// 应用结束使用时调用 [`Self::uninit`]，关闭后调用 IM 服务会返回未初始化错误。
///
/// # 示例
///
/// ```no_run
/// use nim::{Client, InitOption, LoginService};
///
/// fn start(options: InitOption) -> nim::Result<LoginService> {
///     Client::init(options)?;
///     Client::login_service()
/// }
/// ```
#[non_exhaustive]
pub struct Client;

/// 私有化部署时用于选择链路地址的 IP 协议版本。
///
/// # 示例
///
/// ```
/// use nim::{IpProtocolVersion, PrivateServerOption};
///
/// let server = PrivateServerOption {
///     ip_protocol_version: IpProtocolVersion::Ipv6,
///     ..Default::default()
/// };
/// assert_eq!(server.ip_protocol_version, IpProtocolVersion::Ipv6);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum IpProtocolVersion {
    /// 未指定版本。初始化私有化配置时，SDK 将此值按 IPv4 处理。
    Unspecified = 0,
    /// 使用 IPv4，私有化配置的默认值。
    Ipv4 = 1,
    /// 使用 IPv6。
    Ipv6 = 2,
}

/// 初始化时选择的 IM 服务区域。请与 App Key 所属区域保持一致。
///
/// # 示例
///
/// ```
/// use nim::{AppServiceRegion, InitOption};
///
/// // Select Singapore for an App Key registered in that region.
/// let options = InitOption {
///     app_service_region: AppServiceRegion::Sg,
///     ..Default::default()
/// };
/// assert_eq!(options.app_service_region, AppServiceRegion::Sg);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum AppServiceRegion {
    /// 不指定区域，沿用 SDK 的默认行为。
    Unspecified = 0,
    /// 中国大陆。
    Cn = 1,
    /// 新加坡。
    Sg = 2,
}

/// IM 长连接握手使用的协议版本。
///
/// # 示例
///
/// ```
/// use nim::{HandshakeType, LinkOption};
///
/// assert_eq!(LinkOption::default().handshake_type, HandshakeType::Default);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum HandshakeType {
    /// 使用最新握手协议，支持配置密钥交换和通信加密算法。
    Default = 0,
    /// 仅使用 RSA 和 RC4 的兼容模式。
    RsaRc4Only = 1,
}

/// IM 长连接握手时用于密钥交换的非对称加密算法。
///
/// # 示例
///
/// ```
/// use nim::{AsymmetricEncryptionAlgorithm, LinkOption};
///
/// let link = LinkOption::default();
/// assert_eq!(link.asymmetric_encryption_algorithm, AsymmetricEncryptionAlgorithm::Rsa);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum AsymmetricEncryptionAlgorithm {
    /// RSA，SDK 默认值。
    Rsa = 1,
    /// SM2。
    Sm2 = 2,
}

/// IM 和聊天室 TCP 长连接使用的对称加密算法。
/// SM4 系列仅适用于 [`HandshakeType::Default`]。
///
/// # 示例
///
/// ```
/// use nim::{LinkOption, SymmetricEncryptionAlgorithm};
///
/// let link = LinkOption {
///     symmetric_encryption_algorithm: SymmetricEncryptionAlgorithm::Aes128,
///     ..Default::default()
/// };
/// assert_eq!(link.symmetric_encryption_algorithm, SymmetricEncryptionAlgorithm::Aes128);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum SymmetricEncryptionAlgorithm {
    /// RC4，SDK 默认值。
    Rc4 = 1,
    /// AES-128。
    Aes128 = 2,
    /// SM4-ECB。
    Sm4 = 4,
    /// SM4-CBC，使用 PKCS#7 填充。SDK 10.11.25 起支持。
    Sm4Cbc = 128,
    /// SM4-GCM，无填充。SDK 10.11.25 起支持。
    Sm4Gcm = 256,
}

/// 本地数据库的 SQLCipher 兼容版本，仅在 macOS 和 Linux 生效。
///
/// # 示例
///
/// ```
/// use nim::{DatabaseOption, SQLCipherVersion};
///
/// assert_eq!(DatabaseOption::default().sql_cipher_version, SQLCipherVersion::V4);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum SQLCipherVersion {
    /// SQLCipher 3。
    V3 = 3,
    /// SQLCipher 4，SDK 默认值。
    V4 = 4,
}

/// 原生 SDK 日志级别。所选级别及更严重的日志会被记录。
///
/// # 示例
///
/// ```
/// use nim::{BasicOption, SdkLogLevel};
///
/// let basic = BasicOption {
///     sdk_log_level: SdkLogLevel::Warn,
///     ..Default::default()
/// };
/// assert_eq!(basic.sdk_log_level, SdkLogLevel::Warn);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum SdkLogLevel {
    /// 仅记录致命错误。
    Fatal = 1,
    /// 错误。
    Error = 2,
    /// 警告。
    Warn = 3,
    /// 应用运行信息，SDK 默认值。
    App = 5,
    /// 调试信息。
    Pro = 6,
}

/// 融合存储（FCS）请求的鉴权方式。
///
/// # 示例
///
/// ```
/// use nim::{FcsAuthType, FcsOption};
///
/// let storage = FcsOption {
///     fcs_auth_type: FcsAuthType::Refer,
///     custom_auth_refer: "https://example.com/".into(),
///     ..Default::default()
/// };
/// assert_eq!(storage.fcs_auth_type, FcsAuthType::Refer);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum FcsAuthType {
    /// 不启用额外鉴权，SDK 默认值。
    None = 0,
    /// 使用 Refer 信息鉴权。
    Refer = 1,
    /// 使用时间令牌鉴权。
    TimeToken = 2,
    /// 使用 URL 令牌鉴权。
    UrlToken = 3,
    /// 使用自定义鉴权。
    Custom = 4,
}

native_enum! {
    /// 本地链路排列规则和连接统计使用的连接类型。统计回调保留未识别的原始值，初始化时按原值传给 SDK。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::{ConnectionType, LinkArrangementRule};
    ///
    /// let rule = LinkArrangementRule { r#type: ConnectionType::Tls, count: 2 };
    /// assert_eq!(rule.r#type, ConnectionType::Tls);
    /// ```
    pub enum ConnectionType {
        /// 未指定类型，SDK 忽略此类排列规则。
        #[default]
        Unknown = 0,
        /// TCP 长连接。
        Tcp = 1,
        /// QUIC 长连接。
        Quic = 2,
        /// WebSocket 长连接。
        WebSocket = 3,
        /// TLS 长连接。
        Tls = 4,
    }
}

/// WebSocket 和 TLS 长连接的 TLS 配置。
///
/// # 示例
///
/// ```
/// use nim::TransportLayerSecurityOption;
///
/// let tls = TransportLayerSecurityOption {
///     client_ca_file_path: Some("certs/ca.pem".into()),
///     ..Default::default()
/// };
/// assert!(!tls.skip_host_cert_check);
/// ```
#[derive(Clone)]
pub struct TransportLayerSecurityOption {
    /// 是否为 WebSocket 启用 TLS，默认为 `true`。不影响 TLS 长连接的选择。
    pub ssl_connection: bool,
    /// 是否允许自签名证书，默认为 `false`。
    pub allow_self_signed_cert: bool,
    /// 是否跳过证书主机名校验，默认为 `false`。
    pub skip_host_cert_check: bool,
    /// 自定义 CA 证书的 PEM 文件路径。默认为 `None`，使用内置证书。
    pub client_ca_file_path: Option<String>,
}

impl Default for TransportLayerSecurityOption {
    fn default() -> Self {
        Self {
            ssl_connection: true,
            allow_self_signed_cert: false,
            skip_host_cert_check: false,
            client_ca_file_path: None,
        }
    }
}

/// 长连接候选列表中某种链路的排列规则。
///
/// # 示例
///
/// ```
/// use nim::{ConnectionType, LinkArrangementRule, LinkOption};
///
/// let link = LinkOption {
///     link_arrangement_rules: vec![
///         LinkArrangementRule { r#type: ConnectionType::Quic, count: 1 },
///         LinkArrangementRule { r#type: ConnectionType::Tls, count: 2 },
///     ],
///     ..Default::default()
/// };
/// assert_eq!(link.link_arrangement_rules.len(), 2);
/// ```
#[derive(Clone)]
pub struct LinkArrangementRule {
    /// 链路类型。默认值为 `ConnectionType::Unknown`，使用时请指定实际类型。
    pub r#type: ConnectionType,
    /// 该类型在候选列表中出现的次数，默认为 0。
    pub count: u32,
}

impl Default for LinkArrangementRule {
    fn default() -> Self {
        Self {
            r#type: ConnectionType::Unknown,
            count: 0,
        }
    }
}

/// 长连接的超时、握手、链路选择及证书配置。
///
/// # 示例
///
/// ```
/// use nim::{InitOption, LinkOption};
///
/// let options = InitOption {
///     link_option: LinkOption { link_timeout: 8_000, ..Default::default() },
///     ..Default::default()
/// };
/// assert_eq!(options.link_option.link_timeout, 8_000);
/// ```
#[derive(Clone)]
pub struct LinkOption {
    /// 连接超时，单位为毫秒，默认为 5,000。
    pub link_timeout: u64,
    /// 协议请求超时，单位为毫秒，默认为 30,000。
    pub protocol_timeout: u64,
    /// 握手协议版本，默认使用最新版本。
    pub handshake_type: HandshakeType,
    /// 密钥交换算法，默认为 RSA。
    pub asymmetric_encryption_algorithm: AsymmetricEncryptionAlgorithm,
    /// 通信加密算法，默认为 RC4。
    pub symmetric_encryption_algorithm: SymmetricEncryptionAlgorithm,
    /// 按顺序应用的本地链路排列规则。默认为空列表，沿用服务端策略。
    pub link_arrangement_rules: Vec<LinkArrangementRule>,
    /// TLS 配置。默认启用 WebSocket 加密和证书校验。
    pub tls_option: TransportLayerSecurityOption,
}

impl Default for LinkOption {
    fn default() -> Self {
        Self {
            link_timeout: DEFAULT_LINK_TIMEOUT,
            protocol_timeout: DEFAULT_PROTOCOL_TIMEOUT,
            handshake_type: HandshakeType::Default,
            asymmetric_encryption_algorithm: AsymmetricEncryptionAlgorithm::Rsa,
            symmetric_encryption_algorithm: SymmetricEncryptionAlgorithm::Rc4,
            link_arrangement_rules: Vec::new(),
            tls_option: TransportLayerSecurityOption::default(),
        }
    }
}

/// 融合存储（FCS）请求的鉴权和证书校验配置。
///
/// # 示例
///
/// ```
/// use nim::FcsOption;
///
/// let storage = FcsOption {
///     custom_auth_ua: "example-app/1.0".into(),
///     ..Default::default()
/// };
/// assert!(storage.ssl_verify);
/// ```
#[derive(Clone)]
pub struct FcsOption {
    /// 鉴权方式，默认不启用额外鉴权。
    pub fcs_auth_type: FcsAuthType,
    /// 自定义鉴权 Refer 信息，默认为空字符串。
    pub custom_auth_refer: String,
    /// 自定义鉴权 User-Agent，默认为空字符串。
    pub custom_auth_ua: String,
    /// 是否验证服务端的 TLS 证书，默认为 `true`。
    pub ssl_verify: bool,
}

impl Default for FcsOption {
    fn default() -> Self {
        Self {
            fcs_auth_type: FcsAuthType::None,
            custom_auth_refer: String::new(),
            custom_auth_ua: String::new(),
            ssl_verify: true,
        }
    }
}

/// 私有化部署配置。按部署方提供的地址和密钥参数填写，使用公有云时请将初始化选项中的 `private_server_option` 保持为 `None`。
///
/// # 示例
///
/// ```
/// use nim::{InitOption, PrivateServerOption};
///
/// let server = PrivateServerOption {
///     lbs_addresses: vec!["https://lbs.example.com".into()],
///     nos_accelerate_enabled: false,
///     ..Default::default()
/// };
/// let options = InitOption {
///     private_server_option: Some(server),
///     ..Default::default()
/// };
/// assert!(options.private_server_option.is_some());
/// ```
#[derive(Clone)]
pub struct PrivateServerOption {
    /// 链路地址所用的 IP 协议版本，默认为 IPv4。
    pub ip_protocol_version: IpProtocolVersion,
    /// 链路调度服务（LBS）地址列表。首项为主地址，其余为备用地址，默认为空列表。
    pub lbs_addresses: Vec<String>,
    /// 对象存储（NOS）调度服务地址，默认为空字符串。
    pub nos_lbs_address: String,
    /// 默认长连接地址，默认为空字符串。
    pub default_link_address: String,
    /// 默认 IPv6 长连接地址，默认为空字符串。
    pub default_link_address_ipv6: String,
    /// 默认 NOS 上传地址，默认为空字符串。
    pub default_nos_upload_address: String,
    /// 默认 NOS 上传主机，默认为空字符串。
    pub default_nos_upload_host: String,
    /// 拼接 NOS 下载地址的模板，默认为空字符串。
    pub nos_download_address: String,
    /// 本地指定的 NOS 加速域名，默认为空列表。
    pub nos_accelerate_hosts: Vec<String>,
    /// 拼接 NOS 加速下载地址的模板，默认为空字符串。
    pub nos_accelerate_address: String,
    /// 是否使用云端下发的加速域名替换下载地址。默认为 `true`。设置 `false` 后仍可使用本地加速域名。
    pub nos_accelerate_enabled: bool,
    /// NOS 上传分片大小，单位为字节，默认为 4 MiB（4,194,304 字节）。
    pub nos_max_upload_part_size: u64,
    /// 用于 IPv4 地址探测的 URL，默认为空字符串。
    pub probe_ipv4_url: String,
    /// 用于 IPv6 地址探测的 URL，默认为空字符串。
    pub probe_ipv6_url: String,
    /// 非对称公钥参数 A。RSA 使用模数，SM2 使用 X 坐标。默认为空字符串。
    pub asymmetric_encryption_key_a: String,
    /// 非对称公钥参数 B。RSA 使用公钥指数，SM2 使用 Y 坐标。默认为空字符串。
    pub asymmetric_encryption_key_b: String,
    /// 非对称公钥版本号，默认为 0。
    pub asymmetric_encryption_key_version: u32,
}

impl Default for PrivateServerOption {
    fn default() -> Self {
        Self {
            ip_protocol_version: IpProtocolVersion::Ipv4,
            lbs_addresses: Vec::new(),
            nos_lbs_address: String::new(),
            default_link_address: String::new(),
            default_link_address_ipv6: String::new(),
            default_nos_upload_address: String::new(),
            default_nos_upload_host: String::new(),
            nos_download_address: String::new(),
            nos_accelerate_hosts: Vec::new(),
            nos_accelerate_address: String::new(),
            nos_accelerate_enabled: true,
            nos_max_upload_part_size: DEFAULT_UPLOAD_PART_SIZE,
            probe_ipv4_url: String::new(),
            probe_ipv6_url: String::new(),
            asymmetric_encryption_key_a: String::new(),
            asymmetric_encryption_key_b: String::new(),
            asymmetric_encryption_key_version: 0,
        }
    }
}

/// 本地用户数据库的加密、备份和恢复配置。
///
/// # 示例
///
/// ```
/// use nim::DatabaseOption;
///
/// let database = DatabaseOption {
///     backup_interval_time_in_seconds: 24 * 60 * 60,
///     ..Default::default()
/// };
/// assert!(database.enable_backup);
/// ```
#[derive(Clone)]
pub struct DatabaseOption {
    /// 数据库加密密钥。默认为空字符串，表示不提供自定义密钥。
    pub encryption_key: String,
    /// 是否启用本地用户数据备份，默认为 `true`。
    pub enable_backup: bool,
    /// 是否启用本地用户数据恢复，默认为 `false`。
    pub enable_restore: bool,
    /// 备份目录。默认为空字符串，由 SDK 在数据文件所在目录创建 `dbFile.back` 子目录。
    pub backup_folder: String,
    /// 数据库兼容版本，默认为 SQLCipher 4，仅在 macOS 和 Linux 生效。
    pub sql_cipher_version: SQLCipherVersion,
    /// 备份间隔，单位为秒。默认为 0，表示每 3 天备份一次。
    pub backup_interval_time_in_seconds: u64,
}

impl Default for DatabaseOption {
    fn default() -> Self {
        Self {
            encryption_key: String::new(),
            enable_backup: true,
            enable_restore: false,
            backup_folder: String::new(),
            sql_cipher_version: SQLCipherVersion::V4,
            backup_interval_time_in_seconds: 0,
        }
    }
}

/// 客户端的网络、业务开关、日志及统计配置。
///
/// # 示例
///
/// ```
/// use nim::{BasicOption, SdkLogLevel};
///
/// let basic = BasicOption {
///     team_notification_badge: true,
///     sdk_log_level: SdkLogLevel::Warn,
///     ..Default::default()
/// };
/// assert!(basic.team_notification_badge);
/// ```
#[derive(Clone)]
pub struct BasicOption {
    /// 是否使用 HTTPS，默认为 `true`。
    pub use_https: bool,
    /// 是否使用 HTTPDNS 解析域名，默认为 `true`。
    pub use_httpdns: bool,
    /// 是否启用云端会话及会话分组，默认为 `false`。
    pub enable_cloud_conversation: bool,
    /// 是否启用云端好友申请托管，默认为 `false`。
    pub enable_cloud_friend_add_application: bool,
    /// 是否启用云端群申请托管，默认为 `false`。
    pub enable_cloud_team_join_action_info: bool,
    /// 云端会话增量同步时是否触发会话变更通知，默认为 `false`。
    pub enable_conversation_incremental_sync_notify: bool,
    /// 自定义客户端类型，默认为 0。
    pub custom_client_type: u32,
    /// 登录时携带的自定义信息，最多 32 个字符，默认为空字符串。
    pub custom_tag: String,
    /// 单个日志文件的大小上限，单位为字节，默认为 50 MiB（52,428,800 字节）。超出上限时 SDK 将日志文件裁剪至约一半。
    pub log_max_size: u32,
    /// 日志保留天数，默认为 30 天。
    pub log_reserve_days: u32,
    /// 原生 SDK 日志级别，默认为 `SdkLogLevel::App`。
    pub sdk_log_level: SdkLogLevel,
    /// 额外的日志收集目录，默认为 `None`。上报日志时会收集指定目录下的所有文件，请仅指定应用日志目录。
    pub customize_log_collection_directory: Option<String>,
    /// 是否禁用 macOS App Nap，默认为 `true`。
    pub disable_app_nap: bool,
    /// 是否启用云信指南针数据上报，默认为 `true`。
    pub enable_compass: bool,
    /// 群通知是否计入未读数。封装默认为 `false`，显式覆盖原生 SDK 跟随消息的默认策略。
    pub team_notification_badge: bool,
    /// 收到消息撤回通知时是否减少对应会话的未读数，默认为 `false`。
    pub reduce_unread_on_message_recall: bool,
    /// 查询会话时是否仅返回快照，默认为 `true`。设置为 `false` 时构建完整会话信息。
    pub conversation_snapshot: bool,
    /// 云信指南针上报地址。默认为 `None`，使用 SDK 默认地址。
    pub compass_data_endpoint: Option<String>,
    /// A/B 测试策略获取地址。默认为 `None`，使用 SDK 默认地址。
    pub ab_test_endpoint: Option<String>,
}

impl Default for BasicOption {
    fn default() -> Self {
        Self {
            use_https: true,
            use_httpdns: true,
            enable_cloud_conversation: false,
            enable_cloud_friend_add_application: false,
            enable_cloud_team_join_action_info: false,
            enable_conversation_incremental_sync_notify: false,
            custom_client_type: 0,
            custom_tag: String::new(),
            log_max_size: DEFAULT_LOG_MAX_SIZE,
            log_reserve_days: DEFAULT_LOG_RESERVE_DAYS,
            sdk_log_level: SdkLogLevel::App,
            customize_log_collection_directory: None,
            disable_app_nap: true,
            enable_compass: true,
            team_notification_badge: false,
            reduce_unread_on_message_recall: false,
            conversation_snapshot: true,
            compass_data_endpoint: None,
            ab_test_endpoint: None,
        }
    }
}

/// 传给 [`Client::init`] 的初始化配置。未定制的字段可以使用 `..Default::default()`。
///
/// # 示例
///
/// ```
/// use nim::InitOption;
///
/// fn options(app_key: String, directory: String) -> InitOption {
///     InitOption {
///         app_key,
///         app_data_path: directory,
///         ..Default::default()
///     }
/// }
/// # let config = options("demo".into(), "data".into());
/// # assert_eq!(config.app_data_path, "data");
/// ```
#[derive(Clone)]
pub struct InitOption {
    /// 应用的 App Key。默认为空字符串，接入时请填写控制台分配的值。
    pub app_key: String,
    /// 本地应用数据目录。默认为空字符串，使用 SDK 默认目录。
    pub app_data_path: String,
    /// 基础配置，默认使用 [`BasicOption`] 的默认值。
    pub basic_option: BasicOption,
    /// 长连接配置，默认使用 [`LinkOption`] 的默认值。
    pub link_option: LinkOption,
    /// 数据库配置，默认使用 [`DatabaseOption`] 的默认值。
    pub database_option: DatabaseOption,
    /// 融合存储配置，默认使用 [`FcsOption`] 的默认值。
    pub fcs_option: FcsOption,
    /// 初始化阶段的路由抄送配置，默认开启。每次登录的抄送设置由登录选项中的 `route_config` 指定。
    pub route_config: RouteConfig,
    /// 私有化部署配置。默认为 `None`，使用公有云服务。
    pub private_server_option: Option<PrivateServerOption>,
    /// IM 服务区域，初始化时确定。默认不指定区域。设置了私有化部署配置时忽略此项。
    pub app_service_region: AppServiceRegion,
}

impl Default for InitOption {
    fn default() -> Self {
        Self {
            app_key: String::new(),
            app_data_path: String::new(),
            basic_option: BasicOption::default(),
            link_option: LinkOption::default(),
            database_option: DatabaseOption::default(),
            fcs_option: FcsOption::default(),
            route_config: RouteConfig::default(),
            private_server_option: None,
            app_service_region: AppServiceRegion::Unspecified,
        }
    }
}
