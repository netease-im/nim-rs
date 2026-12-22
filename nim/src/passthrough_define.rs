//! HTTP 代理请求、响应及透传通知。

/// 透传服务。客户端初始化后通过 [`Client::passthrough_service`](crate::Client::passthrough_service) 获取。
/// 客户端未初始化时返回 191001。
///
/// # 示例
///
/// ```no_run
/// use nim::{Client, PassthroughService};
///
/// let service: PassthroughService = Client::passthrough_service()?;
/// # Ok::<(), nim::Error>(())
/// ```
#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct PassthroughService;

/// HTTP 代理请求方法。默认使用 GET。
///
/// # 示例
///
/// ```
/// use nim::{ProxyRequest, ProxyRequestMethod};
///
/// let request = ProxyRequest {
///     method: ProxyRequestMethod::Put,
///     path: "/status".into(),
///     body: Some("ready".into()),
///     ..Default::default()
/// };
/// assert_eq!(request.method, ProxyRequestMethod::Put);
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum ProxyRequestMethod {
    /// GET，路径不能为空，请求体须省略或为空。
    #[default]
    Get = 1,
    /// POST，请求体须非空。
    Post = 2,
    /// PUT，请求体须非空。
    Put = 3,
    /// DELETE，请求体可省略。
    Delete = 4,
}

/// [`PassthroughService::http_proxy`] 的请求参数。通过服务器转发到预先配置的地址。
/// 请设置请求路径。所有输入均为 UTF-8 文本，不可包含 NUL。
///
/// # 示例
///
/// ```
/// use nim::{ProxyRequest, ProxyRequestMethod};
///
/// let request = ProxyRequest {
///     path: "/health".into(),
///     header: Some(r#"{"Accept":"text/plain"}"#.into()),
///     ..Default::default()
/// };
/// assert_eq!(request.method, ProxyRequestMethod::Get);
/// assert!(request.body.is_none());
/// ```
#[derive(Debug, Clone, Default)]
pub struct ProxyRequest {
    /// 请求路径，默认空串。GET 请求须指定非空路径。
    pub path: String,
    /// HTTP 方法，默认为 [`ProxyRequestMethod::Get`]。
    pub method: ProxyRequestMethod,
    /// 目标地址的映射标识，默认 `None` 使用服务端默认配置。
    pub zone: Option<String>,
    /// 请求头，提供时须为 JSON 对象文本，默认 `None`。
    pub header: Option<String>,
    /// 请求体，默认 `None`。GET 省略时按空串提交，POST 和 PUT 必须提供非空文本。
    pub body: Option<String>,
}

/// HTTP 代理响应。请求失败时 [`PassthroughService::http_proxy`] 返回 [`Error`](crate::Error)。
///
/// # 示例
///
/// ```
/// use nim::ProxyResponse;
///
/// let response = ProxyResponse { header: "{}".into(), body: "ok".into() };
/// assert_eq!(response.body, "ok");
/// ```
#[derive(Debug, Clone)]
pub struct ProxyResponse {
    /// 服务端返回的响应头文本，可为空。
    pub header: String,
    /// 服务端返回的响应体文本，可为空。
    pub body: String,
}

/// [`PassthroughEvent::ProxyNotify`](crate::PassthroughEvent::ProxyNotify) 接收的透传通知。
///
/// # 示例
///
/// ```
/// use nim::ProxyNotify;
///
/// let notify = ProxyNotify {
///     from_account_id: "alice".into(),
///     body: "updated".into(),
///     time: 1_710_000_000_000,
/// };
/// assert_eq!(notify.from_account_id, "alice");
/// ```
#[derive(Debug, Clone)]
pub struct ProxyNotify {
    /// 发送方账号 ID。
    pub from_account_id: String,
    /// 通知正文。
    pub body: String,
    /// 发送时间戳，单位为毫秒。
    pub time: i64,
}
