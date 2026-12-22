use crate::*;
/// 自定义通知的离线投递、未读计数和客户端标识配置。
///
/// # 示例
///
/// ```
/// use nim::NotificationConfig;
/// let value = NotificationConfig::default();
/// assert!(value.offline_enabled);
/// assert!(value.unread_enabled);
/// ```
#[derive(Clone, Debug)]
pub struct NotificationConfig {
    /// 是否需要存离线消息，默认 true。
    pub offline_enabled: bool,
    /// 是否需要计未读，默认 true。
    pub unread_enabled: bool,
    /// 外部输入标识字段，建议输入时每次串唯一，长度不超过 32 个字符
    pub client_notification_id: Option<String>,
}
impl Default for NotificationConfig {
    fn default() -> Self {
        Self {
            offline_enabled: true,
            unread_enabled: true,
            client_notification_id: Default::default(),
        }
    }
}
/// 自定义通知的推送开关、显示内容和强制推送对象。
///
/// # 示例
///
/// ```
/// use nim::NotificationPushConfig;
/// let value = NotificationPushConfig::default();
/// assert!(value.push_enabled);
/// assert!(value.push_nick_enabled);
/// ```
#[derive(Clone, Debug)]
pub struct NotificationPushConfig {
    /// 是否需要推送通知，默认 true。
    pub push_enabled: bool,
    /// 是否需要推送消息发送者昵称，默认 true。
    pub push_nick_enabled: bool,
    /// 推送文本
    pub push_content: String,
    /// 推送数据
    pub push_payload: String,
    /// 是否强制推送, 忽略用户提醒相关设置，默认 false。
    pub force_push: bool,
    /// 强制推送文案
    pub force_push_content: String,
    /// 强制推送目标账号列表
    pub force_push_account_ids: Vec<String>,
}
impl Default for NotificationPushConfig {
    fn default() -> Self {
        Self {
            push_enabled: true,
            push_nick_enabled: true,
            push_content: Default::default(),
            push_payload: Default::default(),
            force_push: Default::default(),
            force_push_content: Default::default(),
            force_push_account_ids: Default::default(),
        }
    }
}
/// 自定义通知的内容安全检测设置。
///
/// # 示例
///
/// ```
/// use nim::NotificationAntispamConfig;
/// let value = NotificationAntispamConfig::default();
/// assert!(value.antispam_enabled);
/// assert!(value.antispam_custom_message.is_none());
/// ```
#[derive(Clone, Debug)]
pub struct NotificationAntispamConfig {
    /// 指定是否需要过安全通，默认 true。
    pub antispam_enabled: bool,
    /// 自定义消息中需要反垃圾的内容(仅当消息类型为自定义消息时有效), json 格式, 长度不超过 5000 字节, 字段如下 type: int, 1: 文本, 2: 图片, 3: 视频 data: string, 文本内容/图片地址/视频地址
    pub antispam_custom_message: Option<String>,
}
impl Default for NotificationAntispamConfig {
    fn default() -> Self {
        Self {
            antispam_enabled: true,
            antispam_custom_message: Default::default(),
        }
    }
}
/// 自定义通知的抄送开关及目标环境。
///
/// # 示例
///
/// ```
/// use nim::NotificationRouteConfig;
/// let value = NotificationRouteConfig::default();
/// assert!(value.route_enabled);
/// assert!(value.route_environment.is_none());
/// ```
#[derive(Clone, Debug)]
pub struct NotificationRouteConfig {
    /// 是否需要路由通知，默认 true。
    pub route_enabled: bool,
    /// 路由环境变量, 用于指向不同的抄送, 第三方回调等配置
    pub route_environment: Option<String>,
}
impl Default for NotificationRouteConfig {
    fn default() -> Self {
        Self {
            route_enabled: true,
            route_environment: Default::default(),
        }
    }
}
/// 发送自定义通知时的投递、推送、内容安全和抄送配置。
///
/// # 示例
///
/// ```
/// use nim::SendCustomNotificationParams;
/// let value = SendCustomNotificationParams::default();
/// let _notification_config = value.notification_config;
/// ```
#[derive(Clone, Debug, Default)]
pub struct SendCustomNotificationParams {
    /// 通知相关配置
    pub notification_config: NotificationConfig,
    /// 离线推送配置相关
    pub push_config: NotificationPushConfig,
    /// 反垃圾相关配置
    pub antispam_config: NotificationAntispamConfig,
    /// 路由抄送相关配置
    pub route_config: NotificationRouteConfig,
}
/// 接收到的自定义通知，包含收发账号、内容和投递配置。
///
/// # 示例
///
/// ```
/// use nim::CustomNotification;
/// let value = CustomNotification::default();
/// assert!(value.sender_id.is_empty());
/// assert!(value.receiver_id.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct CustomNotification {
    /// 通知发送者账号
    pub sender_id: String,
    /// 通知接收者账号
    pub receiver_id: String,
    /// 通知所属会话类型，默认 Unknown。
    pub conversation_type: ConversationType,
    /// 客户设置时间戳，默认 0。
    pub timestamp: u64,
    /// 通知内容
    pub content: String,
    /// 通知相关配置
    pub notification_config: NotificationConfig,
    /// 离线推送配置相关
    pub push_config: NotificationPushConfig,
    /// 反垃圾相关配置
    pub antispam_config: NotificationAntispamConfig,
    /// 路由抄送相关配置
    pub route_config: NotificationRouteConfig,
}
/// 服务端广播通知，包含发送者、发送时间和广播内容。
///
/// # 示例
///
/// ```
/// use nim::BroadcastNotification;
/// let value = BroadcastNotification::default();
/// assert_eq!(value.id, 0);
/// assert!(value.sender_id.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct BroadcastNotification {
    /// 广播通知 ID
    pub id: u64,
    /// 广播通知发送者账号
    pub sender_id: String,
    /// 广播通知时间戳
    pub timestamp: u64,
    /// 广播通知内容
    pub content: String,
}
/// 通知服务。客户端未初始化时返回 191001。异步请求在关闭时取消等待，丢弃 Future 不会撤销已提交的原生操作。
///
/// # 示例
///
/// ```no_run
/// fn get() -> nim::Result<nim::NotificationService> {
///     nim::Client::notification_service()
/// }
/// ```
#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct NotificationService;
