use crate::*;
/// 聊天室认证方式、动态凭据提供器及登录事件抄送配置。
///
/// # 示例
///
/// ```
/// use nim::ChatroomLoginOption;
/// let value = ChatroomLoginOption::default();
/// assert_eq!(value.auth_type, nim::LoginAuthType::Default);
/// ```
#[derive(Clone, Default)]
pub struct ChatroomLoginOption {
    /// 认证模式，默认 Default。
    pub auth_type: LoginAuthType,
    /// token 获取回调。
    pub token_provider: Option<ChatroomTokenProvider>,
    /// 登陆扩展回调。
    pub login_extension_provider: Option<ChatroomLoginExtensionProvider>,
    /// 路由配置（抄送）配置 SDK 10.9.30
    pub route_config: RouteConfig,
}
/// 进入聊天室时设置的成员标签及进出通知的目标标签。
///
/// # 示例
///
/// ```
/// use nim::ChatroomTagConfig;
/// let value = ChatroomTagConfig::default();
/// assert!(value.tags.is_empty());
/// assert!(value.notify_target_tags.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct ChatroomTagConfig {
    /// 登陆标签
    pub tags: Vec<String>,
    /// 登录登出通知标签
    pub notify_target_tags: String,
}
/// 进入聊天室时提交的账号、认证信息、连接地址提供器及房间内资料。
///
/// # 示例
///
/// ```
/// use nim::ChatroomEnterParams;
/// let value = ChatroomEnterParams::default();
/// assert!(value.account_id.is_empty());
/// assert!(value.token.is_empty());
/// ```
#[derive(Clone)]
pub struct ChatroomEnterParams {
    /// 账号 ID
    pub account_id: String,
    /// 静态 token
    pub token: String,
    /// 进入聊天室后显示的昵称
    pub room_nick: Option<String>,
    /// 进入聊天室后显示的头像
    pub room_avatar: Option<String>,
    /// 登录超时, 单位毫秒，默认 60000。
    pub timeout: u64,
    /// 聊天室登录相关信息
    pub login_option: ChatroomLoginOption,
    /// 匿名模式，默认 false。
    pub anonymous_mode: bool,
    /// 获取聊天室 link 链接地址。
    pub link_provider: Option<ChatroomLinkProvider>,
    /// 用户扩展字段
    pub server_extension: Option<String>,
    /// 通知扩展字段
    pub notification_extension: Option<String>,
    /// 进入聊天室标签信息配置
    pub tag_config: ChatroomTagConfig,
    /// 进入聊天室空间位置信息配置
    pub location_config: Option<ChatroomLocationConfig>,
    /// 反垃圾配置信息
    pub antispam_config: AntispamConfig,
}
impl Default for ChatroomEnterParams {
    fn default() -> Self {
        Self {
            account_id: Default::default(),
            token: Default::default(),
            room_nick: Default::default(),
            room_avatar: Default::default(),
            timeout: 60000,
            login_option: Default::default(),
            anonymous_mode: Default::default(),
            link_provider: Default::default(),
            server_extension: Default::default(),
            notification_extension: Default::default(),
            tag_config: Default::default(),
            location_config: Default::default(),
            antispam_config: Default::default(),
        }
    }
}
/// 进入聊天室成功后返回的房间信息和本人在房间内的成员资料。
///
/// # 示例
///
/// ```
/// use nim::ChatroomEnterResult;
/// let value = ChatroomEnterResult::default();
/// let _chatroom = value.chatroom;
/// ```
#[derive(Clone, Debug, Default)]
pub struct ChatroomEnterResult {
    /// 聊天室信息
    pub chatroom: ChatroomInfo,
    /// 用户信息
    pub self_member: ChatroomMember,
}
native_enum! {
    /// 聊天室客户端的连接、进入、退出及重连状态。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::ChatroomStatus;
    /// let value = ChatroomStatus::Disconnected;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum ChatroomStatus {
        /// 聊天室断开连接
        #[default]
        Disconnected = 0,
        /// 聊天室等待重连
        Waiting = 1,
        /// 聊天室连接过程中
        Connecting = 2,
        /// 聊天室已连接
        Connected = 3,
        /// 聊天室进入中
        Entering = 4,
        /// 聊天室已进入
        Entered = 5,
        /// 聊天室已退出
        Exited = 6,
    }
}
native_enum! {
    /// 聊天室客户端被踢出的原因。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::ChatroomKickedReason;
    /// let value = ChatroomKickedReason::Unknown;
    /// assert_eq!(i32::from(value), -1);
    /// ```
    pub enum ChatroomKickedReason {
        /// 未知
        #[default]
        Unknown = -1,
        /// 聊天室解散
        ChatroomInvalid = 1,
        /// 被管理员踢出
        ByManager = 2,
        /// 多端被踢
        ByConflictLogin = 3,
        /// 静默被踢
        Silently = 4,
        /// 加黑被踢
        BeBlocked = 5,
    }
}
/// 被踢出聊天室的原因和服务端附加信息。
///
/// # 示例
///
/// ```
/// use nim::ChatroomKickedInfo;
/// let value = ChatroomKickedInfo::default();
/// assert_eq!(value.kicked_reason, nim::ChatroomKickedReason::Unknown);
/// assert!(value.server_extension.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct ChatroomKickedInfo {
    /// 被踢原因，默认 Unknown。
    pub kicked_reason: ChatroomKickedReason,
    /// 被踢扩展字段
    pub server_extension: String,
}
