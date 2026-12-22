use crate::*;
/// 数据库信息 SDK 10.9.40
///
/// # 示例
///
/// ```
/// use nim::DatabaseInfo;
/// let value = DatabaseInfo::default();
/// assert!(value.path.is_empty());
/// assert!(value.name.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct DatabaseInfo {
    /// 数据库路径
    pub path: String,
    /// 数据库名称
    pub name: String,
    /// 数据库大小字节
    pub size: u64,
}
/// 从 LBS 响应中解析出的服务地址和各类长连接候选地址。
///
/// # 示例
///
/// ```
/// use nim::LbsResponse;
/// let value = LbsResponse::default();
/// assert!(value.name.is_empty());
/// assert!(value.lbs.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct LbsResponse {
    /// LBS 响应中 common 配置的名称。
    pub name: String,
    /// 主 LBS 服务地址。
    pub lbs: String,
    /// 备用 LBS 服务地址。
    pub backup: String,
    /// 原生 SDK 从 common.nosdl 读取的 NOS 下载地址。
    pub nos: String,
    /// 默认长连接候选地址列表。
    pub default_link: Vec<String>,
    /// HTTPDNS 服务地址列表。
    pub httpdns: Vec<String>,
    /// 原生 SDK 从 common.nos 读取的 NOS 服务地址列表。
    pub nosdl: Vec<String>,
    /// 常规长连接候选地址列表。
    pub link: Vec<String>,
    /// WebSocket 长连接候选地址列表。
    pub weblink: Vec<String>,
    /// QUIC 长连接候选地址列表。
    pub quiclink: Vec<String>,
    /// TLS 长连接候选地址列表。
    pub tlslink: Vec<String>,
}
/// 一次 LBS 地址请求尝试的目标、耗时、结果和诊断信息。
///
/// # 示例
///
/// ```
/// use nim::LbsRecord;
/// let value = LbsRecord::default();
/// assert_eq!(value.code, 0);
/// assert_eq!(value.duration, 0);
/// ```
#[derive(Clone, Debug, Default)]
pub struct LbsRecord {
    /// 本次请求的原始响应码或网络错误码，默认 0。
    pub code: i32,
    /// 本次请求的持续时间，单位毫秒，默认 0。
    pub duration: u32,
    /// 从响应体解析出的地址信息，未能解析时为空。
    pub response: Option<LbsResponse>,
    /// 请求使用的候选地址索引，从 0 开始。预请求的索引为无符号 32 位整数的最大值，默认 0。
    pub index: u32,
    /// 请求结果的诊断信息，未提供时为空字符串。
    pub message: String,
    /// 本次请求开始时的时间戳，单位毫秒。
    pub request_time: i64,
    /// 本次实际请求的 LBS 地址。
    pub request_url: String,
    /// 本次请求是否使用 HTTPDNS 解析得到的 IP 地址，默认 false。
    pub use_http_dns: bool,
}
/// 一次完整的 LBS 地址获取过程，包含起止时间、最终结果和各次请求记录。
///
/// # 示例
///
/// ```
/// use nim::LbsTransaction;
/// let value = LbsTransaction::default();
/// assert_eq!(value.start_time, 0);
/// assert_eq!(value.end_time, 0);
/// ```
#[derive(Clone, Debug, Default)]
pub struct LbsTransaction {
    /// 开始获取 LBS 地址的时间戳，单位毫秒。
    pub start_time: i64,
    /// 收到 LBS 最终结果的时间戳，单位毫秒。
    pub end_time: i64,
    /// 本轮地址获取最终是否成功，默认 false。
    pub succeed: bool,
    /// 本轮地址获取中各次请求的记录，包含失败的尝试。
    pub records: Vec<LbsRecord>,
}
native_enum! {
    /// IP 地址协议族 SDK 10.9.60
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::AddressFamily;
    /// let value = AddressFamily::Unknown;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum AddressFamily {
        /// 未知类型
        #[default]
        Unknown = 0,
        /// IPv4 类型
        Ipv4 = 1,
        /// IPv6 类型
        Ipv6 = 2,
    }
}
/// 建连失败的底层诊断 SDK 10.11.20
///
/// # 示例
///
/// ```
/// use nim::ConnectionErrorDetail;
/// let value = ConnectionErrorDetail::default();
/// assert!(value.code.is_none());
/// assert!(value.description.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct ConnectionErrorDetail {
    /// 底层原始错误码。没有可用数值时为空，错误码来源和详情见 description。
    pub code: Option<i64>,
    /// 底层错误的可读描述
    pub description: String,
}
/// 长链接建连信息 SDK 10.9.60
///
/// # 示例
///
/// ```
/// use nim::ConnectionInfo;
/// let value = ConnectionInfo::default();
/// assert_eq!(value.r#type, nim::ConnectionType::Unknown);
/// assert_eq!(value.family, nim::AddressFamily::Unknown);
/// ```
#[derive(Clone, Debug, Default)]
pub struct ConnectionInfo {
    /// 地址类型 ConnectionType，默认 Unknown。
    pub r#type: ConnectionType,
    /// 地址协议族 AddressFamily，默认 Unknown。
    pub family: AddressFamily,
    /// 目标域名，有可能是 IP 地址与 ipAddress 一致
    pub target: String,
    /// 一个域名可能解析出多个 IP 地址，最终选择建连的地址
    pub ip_address: String,
    /// TLS 证书 hostname 校验使用的域名，未配置时为空 SDK 10.9.90
    pub tls_verify_hostname: Option<String>,
    /// SDK 建连结果码，默认 0。
    pub code: u32,
    /// 建连失败的底层诊断，有可用信息时返回 SDK 10.11.20
    pub error_detail: Option<ConnectionErrorDetail>,
}
/// 统计服务。客户端未初始化时返回 191001。异步请求在关闭时取消等待，丢弃 Future 不会撤销已提交的原生操作。
///
/// # 示例
///
/// ```no_run
/// fn get() -> nim::Result<nim::StatisticsService> {
///     nim::Client::statistics_service()
/// }
/// ```
#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct StatisticsService;
