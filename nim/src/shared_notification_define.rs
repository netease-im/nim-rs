use crate::*;

native_enum! {
    /// 入群验证方式，区分自由加入、申请加入和仅限邀请。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::TeamJoinMode;
    /// let value = TeamJoinMode::Free;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum TeamJoinMode {
        /// 自由加入, 无须验证
        #[default]
        Free = 0,
        /// 需申请, 群主或管理同意后加入
        Apply = 1,
        /// 私有群, 不接受申请, 仅能通过邀请方式入群
        Private = 2,
    }
}
native_enum! {
    /// 群邀请是否需要受邀成员确认。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::TeamAgreeMode;
    /// let value = TeamAgreeMode::Auth;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum TeamAgreeMode {
        /// 需要被邀请人同意
        #[default]
        Auth = 0,
        /// 不需要被邀请人同意
        NoAuth = 1,
    }
}
native_enum! {
    /// 可邀请其他用户入群的成员范围。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::TeamInviteMode;
    /// let value = TeamInviteMode::Manager;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum TeamInviteMode {
        /// 群主, 管理员可以邀请其他人入群
        #[default]
        Manager = 0,
        /// 所有人都可以邀请其他人入群
        All = 1,
    }
}
native_enum! {
    /// 允许修改群基本资料的成员范围。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::TeamUpdateInfoMode;
    /// let value = TeamUpdateInfoMode::Manager;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum TeamUpdateInfoMode {
        /// 群主/管理员可以修改群组资料
        #[default]
        Manager = 0,
        /// 所有人都可以修改群组资料
        All = 1,
    }
}
native_enum! {
    /// 允许修改群扩展信息的成员范围。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::TeamUpdateExtensionMode;
    /// let value = TeamUpdateExtensionMode::Manager;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum TeamUpdateExtensionMode {
        /// 群主/管理员可以修改群组扩展字段
        #[default]
        Manager = 0,
        /// 所有人均可以修改群组扩展字段
        All = 1,
    }
}
native_enum! {
    /// 群内禁言范围，区分不禁言、普通成员禁言和全员禁言。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::TeamChatBannedMode;
    /// let value = TeamChatBannedMode::None;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum TeamChatBannedMode {
        /// 不禁言, 群组成员可以自由发言
        #[default]
        None = 0,
        /// 普通成员禁言, 不包括管理员，群主
        BannedNormal = 1,
        /// 全员禁言, 群组所有成员都被禁言,该状态只能 OpenApi 发起
        BannedAll = 3,
    }
}
/// 群组信息更新信息
///
/// # 示例
///
/// ```
/// use nim::UpdatedTeamInfo;
/// let value = UpdatedTeamInfo::default();
/// assert!(value.name.is_none());
/// assert!(value.member_limit.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct UpdatedTeamInfo {
    /// 新修改群组名称
    pub name: Option<String>,
    /// 群组人数上限
    pub member_limit: Option<u32>,
    /// 群组介绍
    pub intro: Option<String>,
    /// 群组公告
    pub announcement: Option<String>,
    /// 群组头像
    pub avatar: Option<String>,
    /// 服务端扩展字段
    pub server_extension: Option<String>,
    /// 申请入群模式
    pub join_mode: Option<TeamJoinMode>,
    /// 被邀请人入群模式
    pub agree_mode: Option<TeamAgreeMode>,
    /// 群组邀请模式
    pub invite_mode: Option<TeamInviteMode>,
    /// 群组资料修改模式
    pub update_info_mode: Option<TeamUpdateInfoMode>,
    /// 群组扩展字段修改模式
    pub update_extension_mode: Option<TeamUpdateExtensionMode>,
    /// 群禁言状态
    pub chat_banned_mode: Option<TeamChatBannedMode>,
    /// 客户自定义扩展, 由 openApi 设置
    pub customer_extension: Option<String>,
}
/// 群通知消息附件，包含事件类型、目标成员和群资料变更。
///
/// # 示例
///
/// ```
/// use nim::MessageTeamNotificationAttachment;
/// let value = MessageTeamNotificationAttachment::default();
/// assert_eq!(value.r#type, nim::MessageNotificationType::TeamInvite);
/// assert!(value.server_extension.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct MessageTeamNotificationAttachment {
    /// SDK 透传的附件原始报文，默认空字符串。修改结构化字段后请清空。
    pub raw: String,
    /// 通知类型，默认 TeamInvite。
    pub r#type: MessageNotificationType,
    /// 扩展字段
    pub server_extension: Option<String>,
    /// 被操作者 ID 列表
    pub target_ids: Vec<String>,
    /// 群成员是否被禁言，默认 false。
    pub chat_banned: bool,
    /// 群信息更新字段，有相应字段信息，则表示对应字段被修改
    pub updated_team_info: Option<UpdatedTeamInfo>,
}
native_enum! {
    /// 聊天室通知消息对应的事件类型。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::ChatroomMessageNotificationType;
    /// let value = ChatroomMessageNotificationType::MemberEnter;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum ChatroomMessageNotificationType {
        /// 成员进入聊天室
        #[default]
        MemberEnter = 0,
        /// 成员退出聊天室
        MemberExit = 1,
        /// 成员被加入黑名单
        MemberBlockAdded = 2,
        /// 成员被移除黑名单
        MemberBlockRemoved = 3,
        /// 成员被禁言。
        MemberChatBannedAdded = 4,
        /// 成员取消禁言
        MemberChatBannedRemoved = 5,
        /// 聊天室信息更新
        RoomInfoUpdated = 6,
        /// 成员被踢
        MemberKicked = 7,
        /// 成员临时禁言
        MemberTempChatBannedAdded = 8,
        /// 成员解除临时禁言
        MemberTempChatBannedRemoved = 9,
        /// 成员信息更新
        MemberInfoUpdated = 10,
        /// 队列有变更
        QueueChange = 11,
        /// 聊天室被禁言
        ChatBanned = 12,
        /// 聊天室解除禁言
        ChatBannedRemoved = 13,
        /// 聊天室新增标签禁言
        TagTempChatBannedAdded = 14,
        /// 聊天室移除标签禁言
        TagTempChatBannedRemoved = 15,
        /// 聊天室消息撤回
        MessageRevoke = 16,
        /// 聊天室标签更新
        TagsUpdate = 17,
        /// 聊天室成员角色更新
        MemberRoleUpdate = 18,
    }
}
native_enum! {
    /// 聊天室队列的操作权限范围。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::ChatroomQueueLevelMode;
    /// let value = ChatroomQueueLevelMode::Any;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum ChatroomQueueLevelMode {
        /// 所有人都有权限操作
        #[default]
        Any = 0,
        /// 只有创建者/管理员才能操作
        Manager = 1,
    }
}
/// 更新聊天室资料、队列权限和变更通知的参数。
///
/// # 示例
///
/// ```
/// use nim::ChatroomUpdateParams;
/// let value = ChatroomUpdateParams::default();
/// assert!(value.room_name.is_none());
/// assert!(value.announcement.is_none());
/// ```
#[derive(Clone, Debug)]
pub struct ChatroomUpdateParams {
    /// 聊天室名称
    pub room_name: Option<String>,
    /// 聊天室公告
    pub announcement: Option<String>,
    /// 聊天室直播地址
    pub live_url: Option<String>,
    /// 聊天室扩展字段
    pub server_extension: Option<String>,
    /// 是否需要通知，默认 true。
    pub notification_enabled: bool,
    /// 本次操作生成的通知中的扩展字段
    pub notification_extension: String,
    /// 聊天室队列的操作权限，未设置时不更新此项。
    pub queue_level_mode: Option<ChatroomQueueLevelMode>,
}
impl Default for ChatroomUpdateParams {
    fn default() -> Self {
        Self {
            room_name: Default::default(),
            announcement: Default::default(),
            live_url: Default::default(),
            server_extension: Default::default(),
            notification_enabled: true,
            notification_extension: Default::default(),
            queue_level_mode: Default::default(),
        }
    }
}
native_enum! {
    /// 聊天室内的成员身份，决定该成员在房间中的角色。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::ChatroomMemberRole;
    /// let value = ChatroomMemberRole::Normal;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum ChatroomMemberRole {
        /// 普通成员
        #[default]
        Normal = 0,
        /// 创建者
        Creator = 1,
        /// 管理员
        Manager = 2,
        /// 普通游客
        NormalGuest = 3,
        /// 匿名游客
        AnonymousGuest = 4,
        /// 虚构用户
        Virtual = 5,
    }
}
/// 用户进入聊天室时的昵称、头像、进入时间和终端类型。
///
/// # 示例
///
/// ```
/// use nim::ChatroomEnterInfo;
/// let value = ChatroomEnterInfo::default();
/// assert!(value.room_nick.is_empty());
/// assert!(value.room_avatar.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct ChatroomEnterInfo {
    /// 进入聊天室后显示的昵称
    pub room_nick: String,
    /// 进入聊天室后显示的头像
    pub room_avatar: String,
    /// 用户进入聊天室的时间点，默认 0。
    pub enter_time: u64,
    /// 进入的终端类型，默认 0。
    pub client_type: u32,
}
/// 用户在指定聊天室内的身份、资料和禁言等状态。
///
/// # 示例
///
/// ```
/// use nim::ChatroomMember;
/// let value = ChatroomMember::default();
/// assert!(value.room_id.is_empty());
/// assert!(value.account_id.is_empty());
/// ```
#[derive(Clone, Debug)]
pub struct ChatroomMember {
    /// 聊天室 ID
    pub room_id: String,
    /// 成员账号 ID
    pub account_id: String,
    /// 聊天室成员角色，默认 Normal。
    pub member_role: ChatroomMemberRole,
    /// 成员等级, 0 表示未设置
    pub member_level: Option<u32>,
    /// 进入聊天室后显示的昵称
    pub room_nick: Option<String>,
    /// 进入聊天室后显示的头像
    pub room_avatar: Option<String>,
    /// 聊天室成员扩展字段
    pub server_extension: Option<String>,
    /// 用户是否在线，默认 true。
    pub is_online: bool,
    /// 是否在黑名单中，默认 false。
    pub blocked: bool,
    /// 是否禁言，默认 false。
    pub chat_banned: bool,
    /// 是否临时禁言，默认 false。
    pub temp_chat_banned: bool,
    /// 临时禁言时长, 单位秒，默认 0。
    pub temp_chat_banned_duration: u64,
    /// 登录标签
    pub tags: Vec<String>,
    /// 登录登出通知标签
    pub notify_target_tags: String,
    /// 用户进入聊天室的时间点，默认 0。
    pub enter_time: u64,
    /// 更新时间，默认 0。
    pub update_time: u64,
    /// 是否有效，默认 true。
    pub valid: bool,
    /// 多端登录信息
    pub multi_enter_info: Vec<ChatroomEnterInfo>,
}
impl Default for ChatroomMember {
    fn default() -> Self {
        Self {
            room_id: Default::default(),
            account_id: Default::default(),
            member_role: Default::default(),
            member_level: Default::default(),
            room_nick: Default::default(),
            room_avatar: Default::default(),
            server_extension: Default::default(),
            is_online: true,
            blocked: Default::default(),
            chat_banned: Default::default(),
            temp_chat_banned: Default::default(),
            temp_chat_banned_duration: Default::default(),
            tags: Default::default(),
            notify_target_tags: Default::default(),
            enter_time: Default::default(),
            update_time: Default::default(),
            valid: true,
            multi_enter_info: Default::default(),
        }
    }
}
/// 聊天室通知附件的公共信息，记录事件类型、操作者和目标成员。
///
/// # 示例
///
/// ```
/// use nim::ChatroomNotificationAttachment;
/// let value = ChatroomNotificationAttachment::default();
/// assert_eq!(value.r#type, nim::ChatroomMessageNotificationType::MemberEnter);
/// assert!(value.target_ids.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct ChatroomNotificationAttachment {
    /// SDK 透传的附件原始报文，默认空字符串。修改结构化字段后请清空。
    pub raw: String,
    /// 通知类型，默认 MemberEnter。
    pub r#type: ChatroomMessageNotificationType,
    /// 被操作的成员账号列表
    pub target_ids: Vec<String>,
    /// 被操作成员的昵称列表
    pub target_nicks: Vec<String>,
    /// 被操作的标签
    pub target_tag: Option<String>,
    /// 操作者
    pub operator_id: String,
    /// 操作者昵称
    pub operator_nick: String,
    /// 扩展字段
    pub notification_extension: Option<String>,
    /// 更新后的标签
    pub tags: Vec<String>,
    /// 通知携带的聊天室资料变更，未附带时为空。
    pub chatroom_update_params: Option<ChatroomUpdateParams>,
    /// 通知涉及的聊天室成员资料，未附带时为空。
    pub chatroom_member: Option<ChatroomMember>,
}
/// 聊天室消息撤回通知的附件，用于定位被撤回的消息。
///
/// # 示例
///
/// ```
/// use nim::ChatroomMessageRevokeNotificationAttachment;
/// let value = ChatroomMessageRevokeNotificationAttachment::default();
/// assert_eq!(value.r#type, nim::ChatroomMessageNotificationType::MemberEnter);
/// assert!(value.target_ids.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct ChatroomMessageRevokeNotificationAttachment {
    /// SDK 透传的附件原始报文，默认空字符串。修改结构化字段后请清空。
    pub raw: String,
    /// 通知类型，默认 MemberEnter。
    pub r#type: ChatroomMessageNotificationType,
    /// 被操作的成员账号列表
    pub target_ids: Vec<String>,
    /// 被操作成员的昵称列表
    pub target_nicks: Vec<String>,
    /// 被操作的标签
    pub target_tag: Option<String>,
    /// 操作者
    pub operator_id: String,
    /// 操作者昵称
    pub operator_nick: String,
    /// 扩展字段
    pub notification_extension: Option<String>,
    /// 更新后的标签
    pub tags: Vec<String>,
    /// 通知携带的聊天室资料变更，未附带时为空。
    pub chatroom_update_params: Option<ChatroomUpdateParams>,
    /// 通知涉及的聊天室成员资料，未附带时为空。
    pub chatroom_member: Option<ChatroomMember>,
    /// 消息撤回 ID
    pub message_client_id: String,
    /// 消息撤回时间，默认 0。
    pub message_time: u64,
}
/// 聊天室队列元素
///
/// # 示例
///
/// ```
/// use nim::ChatroomQueueElement;
/// let value = ChatroomQueueElement::default();
/// assert!(value.key.is_empty());
/// assert!(value.value.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct ChatroomQueueElement {
    /// 元素的唯一 key，中文不建议超过 64 个字符，英文不建议超过 128 个字符
    pub key: String,
    /// 元素的值
    pub value: String,
    /// 该元素所属于的账号
    pub account_id: Option<String>,
    /// 该元素所属于的账号的昵称
    pub nick: Option<String>,
    /// 其他的扩展字段 JSON String
    pub extension: Option<String>,
}
native_enum! {
    /// 聊天室队列的变更操作类型。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::ChatroomQueueChangeType;
    /// let value = ChatroomQueueChangeType::Unknown;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum ChatroomQueueChangeType {
        /// 未知
        #[default]
        Unknown = 0,
        /// 新增队列元素
        Offer = 1,
        /// 移除队列元素
        Poll = 2,
        /// 清空所有元素
        Drop = 3,
        /// 部分清理
        PartClear = 4,
        /// 批量更新
        BatchUpdate = 5,
        /// 批量添加
        BatchOffer = 6,
    }
}
/// 聊天室队列变更通知的附件，包含操作类型和受影响的元素。
///
/// # 示例
///
/// ```
/// use nim::ChatroomQueueNotificationAttachment;
/// let value = ChatroomQueueNotificationAttachment::default();
/// assert_eq!(value.r#type, nim::ChatroomMessageNotificationType::MemberEnter);
/// assert!(value.target_ids.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct ChatroomQueueNotificationAttachment {
    /// SDK 透传的附件原始报文，默认空字符串。修改结构化字段后请清空。
    pub raw: String,
    /// 通知类型，默认 MemberEnter。
    pub r#type: ChatroomMessageNotificationType,
    /// 被操作的成员账号列表
    pub target_ids: Vec<String>,
    /// 被操作成员的昵称列表
    pub target_nicks: Vec<String>,
    /// 被操作的标签
    pub target_tag: Option<String>,
    /// 操作者
    pub operator_id: String,
    /// 操作者昵称
    pub operator_nick: String,
    /// 扩展字段
    pub notification_extension: Option<String>,
    /// 更新后的标签
    pub tags: Vec<String>,
    /// 通知携带的聊天室资料变更，未附带时为空。
    pub chatroom_update_params: Option<ChatroomUpdateParams>,
    /// 通知涉及的聊天室成员资料，未附带时为空。
    pub chatroom_member: Option<ChatroomMember>,
    /// 队列变更的内容
    pub elements: Vec<ChatroomQueueElement>,
    /// 队列更新类型
    pub queue_change_type: ChatroomQueueChangeType,
}
/// 聊天室禁言状态变更通知的附件。
///
/// # 示例
///
/// ```
/// use nim::ChatroomChatBannedNotificationAttachment;
/// let value = ChatroomChatBannedNotificationAttachment::default();
/// assert_eq!(value.r#type, nim::ChatroomMessageNotificationType::MemberEnter);
/// assert!(value.target_ids.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct ChatroomChatBannedNotificationAttachment {
    /// SDK 透传的附件原始报文，默认空字符串。修改结构化字段后请清空。
    pub raw: String,
    /// 通知类型，默认 MemberEnter。
    pub r#type: ChatroomMessageNotificationType,
    /// 被操作的成员账号列表
    pub target_ids: Vec<String>,
    /// 被操作成员的昵称列表
    pub target_nicks: Vec<String>,
    /// 被操作的标签
    pub target_tag: Option<String>,
    /// 操作者
    pub operator_id: String,
    /// 操作者昵称
    pub operator_nick: String,
    /// 扩展字段
    pub notification_extension: Option<String>,
    /// 更新后的标签
    pub tags: Vec<String>,
    /// 通知携带的聊天室资料变更，未附带时为空。
    pub chatroom_update_params: Option<ChatroomUpdateParams>,
    /// 通知涉及的聊天室成员资料，未附带时为空。
    pub chatroom_member: Option<ChatroomMember>,
    /// 成员是否被禁言，默认 false。
    pub chat_banned: bool,
    /// 成员是否被临时禁言，默认 false。
    pub temp_chat_banned: bool,
    /// 成员临时禁言时长，默认 0。
    pub temp_chat_banned_duration: u64,
}
/// 成员进入聊天室通知的附件，包含进房时的成员状态。
///
/// # 示例
///
/// ```
/// use nim::ChatroomMemberEnterNotificationAttachment;
/// let value = ChatroomMemberEnterNotificationAttachment::default();
/// assert_eq!(value.r#type, nim::ChatroomMessageNotificationType::MemberEnter);
/// assert!(value.target_ids.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct ChatroomMemberEnterNotificationAttachment {
    /// SDK 透传的附件原始报文，默认空字符串。修改结构化字段后请清空。
    pub raw: String,
    /// 通知类型，默认 MemberEnter。
    pub r#type: ChatroomMessageNotificationType,
    /// 被操作的成员账号列表
    pub target_ids: Vec<String>,
    /// 被操作成员的昵称列表
    pub target_nicks: Vec<String>,
    /// 被操作的标签
    pub target_tag: Option<String>,
    /// 操作者
    pub operator_id: String,
    /// 操作者昵称
    pub operator_nick: String,
    /// 扩展字段
    pub notification_extension: Option<String>,
    /// 更新后的标签
    pub tags: Vec<String>,
    /// 通知携带的聊天室资料变更，未附带时为空。
    pub chatroom_update_params: Option<ChatroomUpdateParams>,
    /// 通知涉及的聊天室成员资料，未附带时为空。
    pub chatroom_member: Option<ChatroomMember>,
    /// 成员是否被禁言，默认 false。
    pub chat_banned: bool,
    /// 成员是否被临时禁言，默认 false。
    pub temp_chat_banned: bool,
    /// 成员临时禁言时长，默认 0。
    pub temp_chat_banned_duration: u64,
}
/// 聊天室成员角色变更通知，包含原角色和变更后的成员资料。
///
/// # 示例
///
/// ```
/// use nim::ChatroomMemberRoleUpdateAttachment;
/// let value = ChatroomMemberRoleUpdateAttachment::default();
/// assert_eq!(value.r#type, nim::ChatroomMessageNotificationType::MemberEnter);
/// assert!(value.target_ids.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct ChatroomMemberRoleUpdateAttachment {
    /// SDK 透传的附件原始报文，默认空字符串。修改结构化字段后请清空。
    pub raw: String,
    /// 通知类型，默认 MemberEnter。
    pub r#type: ChatroomMessageNotificationType,
    /// 被操作的成员账号列表
    pub target_ids: Vec<String>,
    /// 被操作成员的昵称列表
    pub target_nicks: Vec<String>,
    /// 被操作的标签
    pub target_tag: Option<String>,
    /// 操作者
    pub operator_id: String,
    /// 操作者昵称
    pub operator_nick: String,
    /// 扩展字段
    pub notification_extension: Option<String>,
    /// 更新后的标签
    pub tags: Vec<String>,
    /// 通知携带的聊天室资料变更，未附带时为空。
    pub chatroom_update_params: Option<ChatroomUpdateParams>,
    /// 通知涉及的聊天室成员资料，未附带时为空。
    pub chatroom_member: Option<ChatroomMember>,
    /// 之前的角色类型，默认 Normal。
    pub previous_role: ChatroomMemberRole,
    /// 当前的成员信息
    pub current_member: ChatroomMember,
}
