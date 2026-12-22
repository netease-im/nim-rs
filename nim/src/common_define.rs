//! 客户端与各服务共用的返回类型和配置。

use crate::ErrorCode;
use std::collections::BTreeMap;

/// SDK 操作的返回值。成功时为 `Ok(T)`，失败时为 [`Error`]。
///
/// # 示例
///
/// ```no_run
/// use nim::{LoginService, LoginStatus, Result};
///
/// fn status(service: &LoginService) -> Result<LoginStatus> {
///     service.get_login_status()
/// }
/// ```
pub type Result<T> = std::result::Result<T, Error>;

/// SDK 返回的错误。建议按 [`code`](Self::code) 判断错误类型，描述和详情仅用于诊断。
///
/// 默认值表示未知错误，描述和详情为空。
///
/// # 示例
///
/// ```
/// use nim::{Error, ErrorCode};
///
/// let error = Error {
///     code: ErrorCode::InvalidParameter as u32,
///     desc: "Invalid parameter".into(),
///     detail: [("field".into(), "account_id".into())].into(),
/// };
/// assert_eq!(error.detail.get("field").map(String::as_str), Some("account_id"));
/// ```
#[derive(Debug, Clone, Default)]
pub struct Error {
    /// 原始错误码，取值见 [`ErrorCode`]。未识别的值也会原样保留。
    pub code: u32,
    /// 错误描述。不同版本的描述文字可能不同。
    pub desc: String,
    /// 与该次调用相关的额外信息，可能包含账号、路径等敏感数据。
    pub detail: BTreeMap<String, String>,
}

impl Error {
    pub(crate) fn new(code: ErrorCode, desc: &str) -> Self {
        Self {
            code: code as u32,
            desc: desc.into(),
            detail: BTreeMap::new(),
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "NIM {} ({})", self.code, self.desc)
    }
}
impl std::error::Error for Error {}

/// 登录事件抄送配置。使用前需在控制台为应用开通抄送。
///
/// # 示例
///
/// ```
/// use nim::{LoginOption, RouteConfig};
///
/// let options = LoginOption {
///     route_config: RouteConfig {
///         route_enabled: true,
///         route_environment: Some("staging".into()),
///     },
///     ..Default::default()
/// };
/// assert_eq!(options.route_config.route_environment.as_deref(), Some("staging"));
/// ```
#[derive(Clone)]
pub struct RouteConfig {
    /// 是否抄送登录事件，默认为 `true`。
    pub route_enabled: bool,
    /// 抄送目标环境。默认为 `None`，使用应用配置的默认环境。
    pub route_environment: Option<String>,
}

impl Default for RouteConfig {
    fn default() -> Self {
        Self {
            route_enabled: true,
            route_environment: None,
        }
    }
}

#[must_use = "dropping the subscription immediately unsubscribes the listener"]
pub(crate) struct Subscription(Option<Box<dyn FnOnce() + Send>>);

impl Subscription {
    pub(crate) fn new(cleanup: impl FnOnce() + Send + 'static) -> Self {
        Self(Some(Box::new(cleanup)))
    }

    pub fn unsubscribe(self) {
        drop(self);
    }
}

impl Drop for Subscription {
    fn drop(&mut self) {
        if let Some(cleanup) = self.0.take() {
            cleanup();
        }
    }
}

impl std::fmt::Debug for Subscription {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Subscription").finish_non_exhaustive()
    }
}

/// 自定义附件解析器注册句柄。保存句柄以继续解析，调用 [`Self::unregister`] 或释放句柄时注销。
/// 每次注册相互独立。客户端反初始化或对应聊天室实例销毁后，旧句柄不会影响新注册。
///
/// # 示例
///
/// ```no_run
/// fn install(service: &nim::MessageService) -> nim::Result<nim::Registration> {
///     service.register_custom_attachment_parser(Box::new(|raw, kind| {
///         (kind == 7).then(|| raw.to_owned())
///     }))
/// }
/// ```
#[derive(Debug)]
#[must_use = "dropping the registration immediately unregisters the parser"]
pub struct Registration(Subscription);

impl Registration {
    pub(crate) fn new(cleanup: impl FnOnce() + Send + 'static) -> Self {
        Self(Subscription::new(cleanup))
    }

    /// 消耗句柄并注销解析器。已经开始的解析仍可能完成。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// fn stop(registration: nim::Registration) {
    ///     registration.unregister();
    /// }
    /// ```
    pub fn unregister(self) {
        self.0.unsubscribe();
    }
}
