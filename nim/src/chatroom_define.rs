use crate::*;
/// 控制聊天室消息是否保存至历史记录及是否优先投递。
///
/// # 示例
///
/// ```
/// use nim::ChatroomMessageConfig;
/// let value = ChatroomMessageConfig::default();
/// assert!(value.history_enabled);
/// assert!(!value.high_priority);
/// ```
#[derive(Clone, Debug)]
pub struct ChatroomMessageConfig {
    /// 是否需要在服务端保存历史消息，默认 true。
    pub history_enabled: bool,
    /// 是否是高优先级消息，默认 false。
    pub high_priority: bool,
}
impl Default for ChatroomMessageConfig {
    fn default() -> Self {
        Self {
            history_enabled: true,
            high_priority: Default::default(),
        }
    }
}
/// 聊天室消息携带的发送者昵称、头像和扩展资料。
///
/// # 示例
///
/// ```
/// use nim::UserInfoConfig;
/// let value = UserInfoConfig::default();
/// assert_eq!(value.user_info_timestamp, 0);
/// assert!(value.sender_nick.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct UserInfoConfig {
    /// 消息发送者 uinfo 的最后更新时间，默认 0。
    pub user_info_timestamp: u64,
    /// 发送方昵称
    pub sender_nick: String,
    /// 发送方头像
    pub sender_avatar: String,
    /// 发送方扩展字段
    pub sender_extension: String,
}
/// 聊天室消息，包含所属房间、发送者、正文、附件及发送状态。
///
/// # 示例
///
/// ```
/// use nim::ChatroomMessage;
/// let value = ChatroomMessage::default();
/// assert!(value.message_client_id.is_empty());
/// assert_eq!(value.sender_client_type, nim::LoginClientType::Unknown);
/// ```
#[derive(Clone, Debug, Default)]
pub struct ChatroomMessage {
    /// 客户端消息 ID
    pub message_client_id: String,
    /// 消息发送方客户端类型，默认 Unknown。
    pub sender_client_type: LoginClientType,
    /// 消息时间, 单位毫秒，默认 0。
    pub create_time: u64,
    /// 消息发送者账号
    pub sender_id: String,
    /// 聊天室 ID
    pub room_id: String,
    /// 消息发送者是否是自己，默认 false。
    pub is_self: bool,
    /// 附件上传状态，默认 Unknown。
    pub attachment_upload_state: MessageAttachmentUploadState,
    /// 消息发送状态，默认 Unknown。
    pub sending_state: MessageSendingState,
    /// 消息类型，默认 Text。
    pub message_type: MessageType,
    /// 消息子类型，默认 0。
    pub sub_type: u32,
    /// 消息内容
    pub text: String,
    /// 消息附属附件
    pub attachment: Option<MessageAttachment>,
    /// 服务端扩展
    pub server_extension: Option<String>,
    /// 第三方扩展字段
    pub callback_extension: Option<String>,
    /// 路由抄送相关配置
    pub route_config: MessageRouteConfig,
    /// 反垃圾相关配置
    pub antispam_config: MessageAntispamConfig,
    /// 消息的目标标签表达式
    pub notify_target_tags: String,
    /// 聊天室消息配置
    pub message_config: ChatroomMessageConfig,
    /// 消息发送时的用户信息
    pub user_info_config: UserInfoConfig,
    /// 消息空间坐标信息配置
    pub location_info: Option<LocationInfo>,
}
/// 发送聊天室消息时的投递范围、消息配置和内容安全策略。
///
/// # 示例
///
/// ```
/// use nim::SendChatroomMessageParams;
/// let value = SendChatroomMessageParams::default();
/// assert!(!value.client_antispam_enabled);
/// assert!(value.client_antispam_replace.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct SendChatroomMessageParams {
    /// 消息相关配置
    pub message_config: ChatroomMessageConfig,
    /// 路由抄送相关配置
    pub route_config: MessageRouteConfig,
    /// 反垃圾相关配置
    pub antispam_config: MessageAntispamConfig,
    /// 是否启用本地反垃圾，默认 false。
    pub client_antispam_enabled: bool,
    /// 反垃圾命中后替换的文本
    pub client_antispam_replace: String,
    /// 定向消息接收者账号列表, 为空表示不定向, 定向消息不存历史
    pub receiver_ids: Vec<String>,
    /// 消息的目标标签表达式
    pub notify_target_tags: String,
    /// 消息空间坐标信息配置
    pub location_info: Option<LocationInfo>,
}
/// 聊天室消息发送结果，包含消息及客户端和服务端内容安全检测结果。
///
/// # 示例
///
/// ```
/// use nim::SendChatroomMessageResult;
/// let value = SendChatroomMessageResult::default();
/// assert!(value.antispam_result.is_empty());
/// assert!(value.client_antispam_result.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct SendChatroomMessageResult {
    /// 发送成功后的消息体
    pub message: ChatroomMessage,
    /// 云端反垃圾返回的结果
    pub antispam_result: String,
    /// 客户端本地反垃圾结果
    pub client_antispam_result: Option<ClientAntispamResult>,
}
/// 按成员角色、黑名单、禁言和在线状态分页查询聊天室成员的条件。
///
/// # 示例
///
/// ```
/// use nim::ChatroomMemberQueryOption;
/// let value = ChatroomMemberQueryOption::default();
/// assert!(value.member_roles.is_empty());
/// assert!(!value.only_blocked);
/// ```
#[derive(Clone, Debug)]
pub struct ChatroomMemberQueryOption {
    /// 需要查询的成员类型
    pub member_roles: Vec<ChatroomMemberRole>,
    /// 是否只返回黑名单成员，默认 false。
    pub only_blocked: bool,
    /// 是否只返回禁言用户，默认 false。
    pub only_chat_banned: bool,
    /// 是否只查询在线成员，默认 false。
    pub only_online: bool,
    /// 偏移量
    pub page_token: String,
    /// 查询数量，默认 100。
    pub limit: u32,
}
impl Default for ChatroomMemberQueryOption {
    fn default() -> Self {
        Self {
            member_roles: Default::default(),
            only_blocked: Default::default(),
            only_chat_banned: Default::default(),
            only_online: Default::default(),
            page_token: Default::default(),
            limit: 100,
        }
    }
}
/// 聊天室成员分页查询结果，包含成员列表及后续分页信息。
///
/// # 示例
///
/// ```
/// use nim::ChatroomMemberListResult;
/// let value = ChatroomMemberListResult::default();
/// assert!(value.page_token.is_empty());
/// assert!(!value.finished);
/// ```
#[derive(Clone, Debug, Default)]
pub struct ChatroomMemberListResult {
    /// 下一次查询的偏移量
    pub page_token: String,
    /// 数据是否拉取完毕，默认 false。
    pub finished: bool,
    /// 拉取的成员列表
    pub member_list: Vec<ChatroomMember>,
}
/// 按时间、方向和消息类型查询聊天室历史消息的条件。
///
/// # 示例
///
/// ```
/// use nim::ChatroomMessageListOption;
/// let value = ChatroomMessageListOption::default();
/// assert_eq!(value.direction, nim::QueryDirection::Desc);
/// assert!(value.message_types.is_empty());
/// ```
#[derive(Clone, Debug)]
pub struct ChatroomMessageListOption {
    /// 消息查询方向，默认 Desc。
    pub direction: QueryDirection,
    /// 消息类型
    pub message_types: Vec<MessageType>,
    /// 开始时间，默认 0。
    pub begin_time: u64,
    /// 查询数量，默认 100。
    pub limit: u32,
}
impl Default for ChatroomMessageListOption {
    fn default() -> Self {
        Self {
            direction: Default::default(),
            message_types: Default::default(),
            begin_time: Default::default(),
            limit: 100,
        }
    }
}
/// 变更聊天室成员角色或等级时提交的设置及通知扩展。
///
/// # 示例
///
/// ```
/// use nim::ChatroomMemberRoleUpdateParams;
/// let value = ChatroomMemberRoleUpdateParams::default();
/// assert_eq!(value.member_role, nim::ChatroomMemberRole::Normal);
/// assert!(value.member_level.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct ChatroomMemberRoleUpdateParams {
    /// 设置的成员角色，默认 Normal。
    pub member_role: ChatroomMemberRole,
    /// 设置用户等级
    pub member_level: Option<u32>,
    /// 通知扩展字段
    pub notification_extension: Option<String>,
}
/// 更新本人在聊天室中的昵称、头像、扩展资料及通知设置。
///
/// # 示例
///
/// ```
/// use nim::ChatroomSelfMemberUpdateParams;
/// let value = ChatroomSelfMemberUpdateParams::default();
/// assert!(value.room_nick.is_none());
/// assert!(value.room_avatar.is_none());
/// ```
#[derive(Clone, Debug)]
pub struct ChatroomSelfMemberUpdateParams {
    /// 聊天室显示的昵称
    pub room_nick: Option<String>,
    /// 聊天室显示的头像
    pub room_avatar: Option<String>,
    /// 成员扩展字段
    pub server_extension: Option<String>,
    /// 是否需要通知，默认 true。
    pub notification_enabled: bool,
    /// 本次操作生成的通知中的扩展字段
    pub notification_extension: String,
    /// 更新信息持久化，默认 false。
    pub persistence: bool,
}
impl Default for ChatroomSelfMemberUpdateParams {
    fn default() -> Self {
        Self {
            room_nick: Default::default(),
            room_avatar: Default::default(),
            server_extension: Default::default(),
            notification_enabled: true,
            notification_extension: Default::default(),
            persistence: Default::default(),
        }
    }
}
/// 对匹配指定标签的聊天室成员设置临时禁言的条件和时长。
///
/// # 示例
///
/// ```
/// use nim::ChatroomTagTempChatBannedParams;
/// let value = ChatroomTagTempChatBannedParams::default();
/// assert!(value.target_tag.is_empty());
/// assert!(value.notify_target_tags.is_empty());
/// ```
#[derive(Clone, Debug)]
pub struct ChatroomTagTempChatBannedParams {
    /// 禁言的 tag
    pub target_tag: String,
    /// 消息的目标标签表达式
    pub notify_target_tags: String,
    /// 禁言时长, 单位秒，默认 0。
    pub duration: u64,
    /// 是否需要通知，默认 true。
    pub notification_enabled: bool,
    /// 本次操作生成的通知中的扩展字段
    pub notification_extension: String,
}
impl Default for ChatroomTagTempChatBannedParams {
    fn default() -> Self {
        Self {
            target_tag: Default::default(),
            notify_target_tags: Default::default(),
            duration: Default::default(),
            notification_enabled: true,
            notification_extension: Default::default(),
        }
    }
}
/// 按指定标签分页查询聊天室成员的条件。
///
/// # 示例
///
/// ```
/// use nim::ChatroomTagMemberOption;
/// let value = ChatroomTagMemberOption::default();
/// assert!(value.tag.is_empty());
/// assert!(value.page_token.is_empty());
/// ```
#[derive(Clone, Debug)]
pub struct ChatroomTagMemberOption {
    /// 标签
    pub tag: String,
    /// 偏移量
    pub page_token: String,
    /// 查询条数，默认 100。
    pub limit: u32,
}
impl Default for ChatroomTagMemberOption {
    fn default() -> Self {
        Self {
            tag: Default::default(),
            page_token: Default::default(),
            limit: 100,
        }
    }
}
/// 更新聊天室成员标签及变更通知的接收范围。
///
/// # 示例
///
/// ```
/// use nim::ChatroomTagsUpdateParams;
/// let value = ChatroomTagsUpdateParams::default();
/// assert!(value.tags.is_none());
/// assert!(value.notify_target_tags.is_none());
/// ```
#[derive(Clone, Debug)]
pub struct ChatroomTagsUpdateParams {
    /// 标签
    pub tags: Option<Vec<String>>,
    /// 消息的目标标签表达式
    pub notify_target_tags: Option<String>,
    /// 是否需要通知，默认 true。
    pub notification_enabled: bool,
    /// 本次操作生成的通知中的扩展字段
    pub notification_extension: String,
}
impl Default for ChatroomTagsUpdateParams {
    fn default() -> Self {
        Self {
            tags: Default::default(),
            notify_target_tags: Default::default(),
            notification_enabled: true,
            notification_extension: Default::default(),
        }
    }
}
/// 按标签、消息类型和时间范围查询聊天室历史消息的条件。
///
/// # 示例
///
/// ```
/// use nim::ChatroomTagMessageOption;
/// let value = ChatroomTagMessageOption::default();
/// assert!(value.tags.is_empty());
/// assert!(value.message_types.is_empty());
/// ```
#[derive(Clone, Debug)]
pub struct ChatroomTagMessageOption {
    /// 查询的标签
    pub tags: Vec<String>,
    /// 消息类型
    pub message_types: Vec<MessageType>,
    /// 查询起始时间，默认 0。
    pub begin_time: u64,
    /// 查询结束时间，默认 0。
    pub end_time: u64,
    /// 查询条数，默认 100。
    pub limit: u32,
    /// 查询方向，默认 Desc。
    pub direction: QueryDirection,
}
impl Default for ChatroomTagMessageOption {
    fn default() -> Self {
        Self {
            tags: Default::default(),
            message_types: Default::default(),
            begin_time: Default::default(),
            end_time: Default::default(),
            limit: 100,
            direction: Default::default(),
        }
    }
}
/// 聊天室服务。仅保存 SDK 实例 ID，实例销毁后请停止使用。异步请求在关闭时取消等待，丢弃 Future 不会撤销已提交的原生操作。
///
/// # 示例
///
/// ```no_run
/// fn get(client: &nim::ChatroomClient) -> nim::Result<nim::ChatroomService> {
///     client.chatroom_service()
/// }
/// ```
#[derive(Clone, Copy)]
pub struct ChatroomService(pub(crate) u32);
