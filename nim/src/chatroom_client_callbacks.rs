use std::sync::Arc;

/// 聊天室动态令牌提供器。SDK 在连接或重连时同步传入房间 ID 和账号。
/// 引用仅本次调用有效，请从缓存读取并立即返回，勿在 SDK 线程阻塞。
/// 动态令牌认证时返回 `None` 或空令牌会导致回调失败（191003）。
///
/// # 示例
///
/// ```
/// use nim::ChatroomTokenProvider;
/// use std::sync::Arc;
///
/// fn cached_token(token: String) -> ChatroomTokenProvider {
///     Arc::new(move |room, account| {
///         (room == "42" && account == "alice").then(|| token.clone())
///     })
/// }
/// # assert_eq!(cached_token(String::new())("42", "bob"), None);
/// ```
pub type ChatroomTokenProvider = Arc<dyn Fn(&str, &str) -> Option<String> + Send + Sync>;

/// 聊天室登录扩展提供器。SDK 工作线程同步传入房间 ID 和账号，引用仅本次调用有效。
/// 请立即返回缓存的扩展信息。第三方认证时返回 `None` 会导致回调失败（191003）。
///
/// # 示例
///
/// ```
/// use nim::ChatroomLoginExtensionProvider;
/// use std::sync::Arc;
///
/// let extension: ChatroomLoginExtensionProvider = Arc::new(|room, _| Some(room.to_owned()));
/// assert_eq!(extension("42", "alice").as_deref(), Some("42"));
/// ```
pub type ChatroomLoginExtensionProvider = ChatroomTokenProvider;

/// 聊天室连接地址提供器。进入前须准备好地址列表，SDK 在进入和重连时同步读取。
/// 参数依次为 SDK 当前记录的房间 ID 和账号，仅本次调用有效。首次进入时房间 ID
/// 可能为空，切换房间时可能仍为旧 ID，建议直接捕获目标房间的缓存地址。
/// 请勿在 SDK 工作线程等待网络请求。未配置此提供器返回 191004，空列表或
/// 地址格式非法返回 191003。地址格式为主机名或 IPv4 地址后接冒号和十进制端口。
///
/// # 示例
///
/// ```
/// use nim::ChatroomLinkProvider;
/// use std::sync::Arc;
///
/// let links: ChatroomLinkProvider = Arc::new(|_, _| vec!["room.example.com:443".into()]);
/// assert_eq!(links("", "alice"), ["room.example.com:443"]);
/// ```
pub type ChatroomLinkProvider = Arc<dyn Fn(&str, &str) -> Vec<String> + Send + Sync>;
