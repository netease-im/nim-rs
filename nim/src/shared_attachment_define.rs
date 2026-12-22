use crate::*;
native_enum! {
    /// 会话的业务类型，用于区分单聊、群聊等会话。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::ConversationType;
    /// let value = ConversationType::Unknown;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum ConversationType {
        /// 未知
        #[default]
        Unknown = 0,
        /// 单聊
        P2P = 1,
        /// 群聊
        Team = 2,
        /// 超大群
        SuperTeam = 3,
    }
}
native_enum! {
    /// 会话最近一条消息的状态，区分普通消息、已撤回消息和客户端填充的消息。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::LastMessageState;
    /// let value = LastMessageState::Default;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum LastMessageState {
        /// 默认
        #[default]
        Default = 0,
        /// 已撤回
        Revoked = 1,
        /// 客户端回填
        ClientFill = 2,
    }
}
/// 用于定位消息的引用信息，包含会话、消息标识及发送时间。
///
/// # 示例
///
/// ```
/// use nim::MessageRefer;
/// let value = MessageRefer::default();
/// assert!(value.sender_id.is_empty());
/// assert!(value.receiver_id.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct MessageRefer {
    /// 发送方账号
    pub sender_id: String,
    /// 接收方账号
    pub receiver_id: String,
    /// 客户端消息 id
    pub message_client_id: String,
    /// 服务端消息 id
    pub message_server_id: String,
    /// 会话类型，默认 Unknown。
    pub conversation_type: ConversationType,
    /// 会话 ID
    pub conversation_id: String,
    /// 消息时间，默认 0。
    pub create_time: u64,
}
native_enum! {
    /// 消息内容类别，用于区分文本、图片、文件和自定义消息等。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::MessageType;
    /// let value = MessageType::Text;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum MessageType {
        /// 文本
        #[default]
        Text = 0,
        /// 图片
        Image = 1,
        /// 语音
        Audio = 2,
        /// 视频
        Video = 3,
        /// 位置
        Location = 4,
        /// 通知
        Notification = 5,
        /// 文件
        File = 6,
        /// 提醒
        Tip = 10,
        /// 机器人
        Robot = 11,
        /// 话单
        Call = 12,
        /// 自定义
        Custom = 100,
    }
}
native_enum! {
    /// 消息发送进度及最终结果。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::MessageSendingState;
    /// let value = MessageSendingState::Unknown;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum MessageSendingState {
        /// 未知, 如果消息不是从这个端发送的
        #[default]
        Unknown = 0,
        /// 已发送
        Succeeded = 1,
        /// 发送失败
        Failed = 2,
        /// 发送中
        Sending = 3,
    }
}
native_enum! {
    /// 附件内容类型，用于选择相应的附件数据结构。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::MessageAttachmentType;
    /// let value = MessageAttachmentType::Universal;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum MessageAttachmentType {
        /// 通用
        #[default]
        Universal = 0,
        /// 图片
        Image = 1,
        /// 语音
        Audio = 2,
        /// 视频
        Video = 3,
        /// 位置
        Location = 4,
        /// 群通知
        TeamNotification = 5,
        /// 文件
        File = 6,
        /// 话单
        Call = 7,
        /// 聊天室通知
        ChatroomNotification = 8,
        /// 聊天室消息撤回
        ChatroomMessageRevokeNotification = 9,
        /// 聊天室队列变更
        ChatroomQueueNotification = 10,
        /// 聊天室禁言
        ChatroomChatBannedNotification = 11,
        /// 聊天室成员进入
        ChatroomMemberEnterNotification = 12,
        /// 聊天室成员角色变更
        ChatroomMemberRoleUpdateNotification = 13,
        /// 自定义消息
        Custom = 100,
    }
}
/// 消息附件，默认是原文为空的通用附件。
///
/// 图片、音频、视频、文件和位置附件的 `raw` 留空时，SDK 在 IM 发送、本地写入和聊天室发送时生成报文。
/// IM 还支持生成话单报文。对这些可自动生成的报文，修改结构化字段后请清空旧的 `raw`。
/// 聊天室发送话单时必须提供非空的 `raw`。
/// 自定义附件在注册了解析器且解析成功时保存解析结果，其余情况保留原文。
///
/// # 示例
///
/// ```
/// use nim::{MessageAttachment, MessageImageAttachment};
/// let image = MessageImageAttachment { path: "photo.jpg".into(), ..Default::default() };
/// let attachment: MessageAttachment = image.into();
/// assert!(matches!(attachment, MessageAttachment::Image(_)));
/// ```
#[derive(Clone, Debug)]
pub enum MessageAttachment {
    /// 通用附件，内容为原始报文。
    Universal(String),
    /// 自定义附件，内容为业务提供的原始报文。
    Custom(String),
    /// SDK 返回未知类型或缺少对应的结构化数据，仅保留编号和原始报文。
    Unknown {
        /// SDK 返回的附件类型编号。
        kind: i32,
        /// SDK 返回的原始报文。
        raw: String,
    },
    /// 文件类消息附件的本地路径、远端地址、文件属性和上传状态。
    File(Box<MessageFileAttachment>),
    /// 图片消息附件，包含文件资料和图片尺寸。
    Image(Box<MessageImageAttachment>),
    /// 音频消息附件，包含文件资料和音频时长。
    Audio(Box<MessageAudioAttachment>),
    /// 视频消息附件，包含文件资料、视频时长和画面尺寸。
    Video(Box<MessageVideoAttachment>),
    /// 地理位置消息附件，包含经纬度和地址描述。
    Location(Box<MessageLocationAttachment>),
    /// 通话消息附件，包含频道、通话状态和参与者时长。
    Call(Box<MessageCallAttachment>),
    /// 群通知消息附件，包含事件类型、目标成员和群资料变更。
    TeamNotification(Box<MessageTeamNotificationAttachment>),
    /// 聊天室通知附件的公共信息，记录事件类型、操作者和目标成员。
    ChatroomNotification(Box<ChatroomNotificationAttachment>),
    /// 聊天室消息撤回通知的附件，用于定位被撤回的消息。
    ChatroomMessageRevokeNotification(Box<ChatroomMessageRevokeNotificationAttachment>),
    /// 聊天室队列变更通知的附件，包含操作类型和受影响的元素。
    ChatroomQueueNotification(Box<ChatroomQueueNotificationAttachment>),
    /// 聊天室禁言状态变更通知的附件。
    ChatroomChatBannedNotification(Box<ChatroomChatBannedNotificationAttachment>),
    /// 成员进入聊天室通知的附件，包含进房时的成员状态。
    ChatroomMemberEnterNotification(Box<ChatroomMemberEnterNotificationAttachment>),
    /// 聊天室成员角色变更通知，包含原角色和变更后的成员资料。
    ChatroomMemberRoleUpdateNotification(Box<ChatroomMemberRoleUpdateAttachment>),
}

impl Default for MessageAttachment {
    fn default() -> Self {
        Self::Universal(String::new())
    }
}

impl MessageAttachment {
    /// 将业务附件转换为自定义消息附件，原样传递业务提供的报文。
    ///
    /// # 示例
    ///
    /// ```
    /// struct Sticker(String);
    /// impl nim::CustomAttachment for Sticker {
    ///     fn into_raw(self) -> String { self.0 }
    /// }
    /// let attachment = nim::MessageAttachment::custom(Sticker("wave".into()));
    /// assert_eq!(attachment.raw(), "wave");
    /// ```
    pub fn custom(value: impl CustomAttachment) -> Self {
        Self::Custom(value.into_raw())
    }
}

/// 业务自定义附件的报文转换接口。已有字符串可以直接用 [`MessageAttachment::Custom`]。
///
/// # 示例
///
/// ```
/// struct Sticker(u32);
/// impl nim::CustomAttachment for Sticker {
///     fn into_raw(self) -> String { self.0.to_string() }
/// }
/// let attachment = nim::MessageAttachment::custom(Sticker(42));
/// assert_eq!(attachment.raw(), "42");
/// ```
pub trait CustomAttachment {
    /// 消费业务附件并返回待透传的原始报文，格式由业务约定。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::CustomAttachment;
    /// struct Sticker(String);
    /// impl CustomAttachment for Sticker {
    ///     fn into_raw(self) -> String { self.0 }
    /// }
    /// assert_eq!(Sticker("wave".into()).into_raw(), "wave");
    /// ```
    fn into_raw(self) -> String;
}

/// 文件、图片、音频和视频附件的公共文件属性。
///
/// # 示例
///
/// ```
/// fn has_local_file_path(file: &dyn nim::FileAttachment) -> bool {
///     !file.path().is_empty()
/// }
/// assert!(!has_local_file_path(&nim::MessageImageAttachment::default()));
/// ```
pub trait FileAttachment {
    /// 文件的远端地址，未设置时为空字符串。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::FileAttachment;
    /// assert!(nim::MessageFileAttachment::default().url().is_empty());
    /// ```
    fn url(&self) -> &str;

    /// 文件的本地路径，未设置时为空字符串。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::FileAttachment;
    /// assert!(nim::MessageAudioAttachment::default().path().is_empty());
    /// ```
    fn path(&self) -> &str;

    /// 文件大小，单位为字节，默认 0。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::FileAttachment;
    /// assert_eq!(nim::MessageVideoAttachment::default().size(), 0);
    /// ```
    fn size(&self) -> u64;
}

macro_rules! impl_file_attachment {
    ($($ty:ty),+) => {
        $(impl FileAttachment for $ty {
            fn url(&self) -> &str { &self.url }
            fn path(&self) -> &str { &self.path }
            fn size(&self) -> u64 { self.size }
        })+
    };
}

impl_file_attachment!(
    MessageFileAttachment,
    MessageImageAttachment,
    MessageAudioAttachment,
    MessageVideoAttachment
);

native_enum! {
    /// 消息撤回方式，区分适用的会话类型和撤回范围。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::MessageRevokeType;
    /// let value = MessageRevokeType::Undefined;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum MessageRevokeType {
        /// 未定义
        #[default]
        Undefined = 0,
        /// 点对点双向撤回
        P2PBothWays = 1,
        /// 群双向撤回
        TeamBothWays = 2,
        /// 超大群双向撤回
        SuperTeamBothWays = 3,
        /// 点对点单向撤回
        P2POneWay = 4,
        /// 群单向撤回
        TeamOneWay = 5,
    }
}
/// 会话最近一条消息的摘要，包含消息引用、内容和发送或撤回状态。
///
/// # 示例
///
/// ```
/// use nim::LastMessage;
/// let value = LastMessage::default();
/// assert_eq!(value.last_message_state, nim::LastMessageState::Default);
/// assert!(value.message_refer.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct LastMessage {
    /// 最后一条消息状态，默认 Default。
    pub last_message_state: LastMessageState,
    /// 最后一条消息引用
    pub message_refer: Option<MessageRefer>,
    /// 最后一条消息类型
    pub message_type: Option<MessageType>,
    /// 消息子类型
    pub sub_type: Option<u32>,
    /// 消息发送状态
    pub sending_state: Option<MessageSendingState>,
    /// 消息文本内容或撤回附言
    pub text: String,
    /// 消息附件
    pub attachment: Option<MessageAttachment>,
    /// 消息撤回者账号
    pub revoke_account_id: Option<String>,
    /// 消息撤回类型
    pub revoke_type: Option<MessageRevokeType>,
    /// 发送者账号信息
    pub sender_id: Option<String>,
    /// 如果是正常接收的消息，则显示发送者昵称。如果是被撤回的消息，则显示消息撤回者昵称。显示规则：如果是好友，则返回好友备注，否则如果是群成员，返回群成员昵称，否则返回用户昵称
    pub sender_name: Option<String>,
    /// 扩展信息
    pub server_extension: Option<String>,
    /// 第三方扩展字段
    pub callback_extension: Option<String>,
}
/// 云端会话资料，包含最近一条消息、未读数、置顶和分组信息。
///
/// # 示例
///
/// ```
/// use nim::Conversation;
/// let value = Conversation::default();
/// assert!(value.conversation_id.is_empty());
/// assert_eq!(value.r#type, nim::ConversationType::Unknown);
/// ```
#[derive(Clone, Debug, Default)]
pub struct Conversation {
    /// 会话标识
    pub conversation_id: String,
    /// 会话类型，默认 Unknown。
    pub r#type: ConversationType,
    /// 会话名称
    pub name: Option<String>,
    /// 会话头像
    pub avatar: Option<String>,
    /// 免打扰，默认 false。
    pub mute: bool,
    /// 置顶，默认 false。
    pub stick_top: bool,
    /// 会话分组 ID 列表
    pub group_ids: Vec<String>,
    /// 本地扩展信息
    pub local_extension: Option<String>,
    /// 服务端扩展信息
    pub server_extension: Option<String>,
    /// 最后一条消息
    pub last_message: Option<LastMessage>,
    /// 未读计数，默认 0。
    pub unread_count: u32,
    /// 会话排序时间，默认 0。
    pub sort_order: u64,
    /// 会话创建时间，默认 0。
    pub create_time: u64,
    /// 会话更新时间，默认 0。
    pub update_time: u64,
    /// 会话已读时间戳，多端同步，该时间之前的消息均为已读 SDK 10.9.0，默认 0。
    pub last_read_time: u64,
}
native_enum! {
    /// 消息附件的上传进度状态。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::MessageAttachmentUploadState;
    /// let value = MessageAttachmentUploadState::Unknown;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum MessageAttachmentUploadState {
        /// 未知, 不存在附件或不需要上传的附件
        #[default]
        Unknown = 0,
        /// 上传成功, 存在存储地址
        Succeeded = 1,
        /// 上传失败
        Failed = 2,
        /// 上传中
        Uploading = 3,
    }
}
/// 文件类消息附件的本地路径、远端地址、文件属性和上传状态。
///
/// # 示例
///
/// ```
/// use nim::MessageFileAttachment;
/// let value = MessageFileAttachment::default();
/// assert_eq!(value.size, 0);
/// assert!(value.md5.is_empty());
/// ```
#[derive(Clone, Debug)]
pub struct MessageFileAttachment {
    /// SDK 透传的附件原始报文，默认空字符串。修改结构化字段后请清空。
    pub raw: String,
    /// 文件大小，默认 0。
    pub size: u64,
    /// 文件 md5
    pub md5: String,
    /// 文件 url
    pub url: String,
    /// 文件显示名称
    pub name: String,
    /// 文件本地路径
    pub path: String,
    /// 文件扩展名
    pub ext: String,
    /// 文件存储场景，默认 "nim_default_im"。
    pub scene_name: String,
    /// 附件上传状态，默认 Unknown。
    pub upload_state: MessageAttachmentUploadState,
}
impl Default for MessageFileAttachment {
    fn default() -> Self {
        Self {
            raw: String::new(),
            size: Default::default(),
            md5: Default::default(),
            url: Default::default(),
            name: Default::default(),
            path: Default::default(),
            ext: Default::default(),
            scene_name: "nim_default_im".into(),
            upload_state: Default::default(),
        }
    }
}
/// 图片消息附件，包含文件资料和图片尺寸。
///
/// # 示例
///
/// ```
/// use nim::MessageImageAttachment;
/// let value = MessageImageAttachment::default();
/// assert_eq!(value.size, 0);
/// assert!(value.md5.is_empty());
/// ```
#[derive(Clone, Debug)]
pub struct MessageImageAttachment {
    /// SDK 透传的附件原始报文，默认空字符串。修改结构化字段后请清空。
    pub raw: String,
    /// 文件大小，默认 0。
    pub size: u64,
    /// 文件 md5
    pub md5: String,
    /// 文件 url
    pub url: String,
    /// 文件显示名称
    pub name: String,
    /// 文件本地路径
    pub path: String,
    /// 文件扩展名
    pub ext: String,
    /// 文件存储场景，默认 "nim_default_im"。
    pub scene_name: String,
    /// 附件上传状态，默认 Unknown。
    pub upload_state: MessageAttachmentUploadState,
    /// 图片宽度，默认 0。
    pub width: u32,
    /// 图片高度，默认 0。
    pub height: u32,
}
impl Default for MessageImageAttachment {
    fn default() -> Self {
        Self {
            raw: String::new(),
            size: Default::default(),
            md5: Default::default(),
            url: Default::default(),
            name: Default::default(),
            path: Default::default(),
            ext: Default::default(),
            scene_name: "nim_default_im".into(),
            upload_state: Default::default(),
            width: Default::default(),
            height: Default::default(),
        }
    }
}
/// 音频消息附件，包含文件资料和音频时长。
///
/// # 示例
///
/// ```
/// use nim::MessageAudioAttachment;
/// let value = MessageAudioAttachment::default();
/// assert_eq!(value.size, 0);
/// assert!(value.md5.is_empty());
/// ```
#[derive(Clone, Debug)]
pub struct MessageAudioAttachment {
    /// SDK 透传的附件原始报文，默认空字符串。修改结构化字段后请清空。
    pub raw: String,
    /// 文件大小，默认 0。
    pub size: u64,
    /// 文件 md5
    pub md5: String,
    /// 文件 url
    pub url: String,
    /// 文件显示名称
    pub name: String,
    /// 文件本地路径
    pub path: String,
    /// 文件扩展名
    pub ext: String,
    /// 文件存储场景，默认 "nim_default_im"。
    pub scene_name: String,
    /// 附件上传状态，默认 Unknown。
    pub upload_state: MessageAttachmentUploadState,
    /// 语音文件播放时长，默认 0。
    pub duration: u32,
}
impl Default for MessageAudioAttachment {
    fn default() -> Self {
        Self {
            raw: String::new(),
            size: Default::default(),
            md5: Default::default(),
            url: Default::default(),
            name: Default::default(),
            path: Default::default(),
            ext: Default::default(),
            scene_name: "nim_default_im".into(),
            upload_state: Default::default(),
            duration: Default::default(),
        }
    }
}
/// 视频消息附件，包含文件资料、视频时长和画面尺寸。
///
/// # 示例
///
/// ```
/// use nim::MessageVideoAttachment;
/// let value = MessageVideoAttachment::default();
/// assert_eq!(value.size, 0);
/// assert!(value.md5.is_empty());
/// ```
#[derive(Clone, Debug)]
pub struct MessageVideoAttachment {
    /// SDK 透传的附件原始报文，默认空字符串。修改结构化字段后请清空。
    pub raw: String,
    /// 文件大小，默认 0。
    pub size: u64,
    /// 文件 md5
    pub md5: String,
    /// 文件 url
    pub url: String,
    /// 文件显示名称
    pub name: String,
    /// 文件本地路径
    pub path: String,
    /// 文件扩展名
    pub ext: String,
    /// 文件存储场景，默认 "nim_default_im"。
    pub scene_name: String,
    /// 附件上传状态，默认 Unknown。
    pub upload_state: MessageAttachmentUploadState,
    /// 视频文件播放时长，默认 0。
    pub duration: u32,
    /// 视频宽度，默认 0。
    pub width: u32,
    /// 视频高度，默认 0。
    pub height: u32,
}
impl Default for MessageVideoAttachment {
    fn default() -> Self {
        Self {
            raw: String::new(),
            size: Default::default(),
            md5: Default::default(),
            url: Default::default(),
            name: Default::default(),
            path: Default::default(),
            ext: Default::default(),
            scene_name: "nim_default_im".into(),
            upload_state: Default::default(),
            duration: Default::default(),
            width: Default::default(),
            height: Default::default(),
        }
    }
}
/// 地理位置消息附件，包含经纬度和地址描述。
///
/// # 示例
///
/// ```
/// use nim::MessageLocationAttachment;
/// let value = MessageLocationAttachment::default();
/// assert_eq!(value.latitude, 0.0);
/// assert_eq!(value.longitude, 0.0);
/// ```
#[derive(Clone, Debug, Default)]
pub struct MessageLocationAttachment {
    /// SDK 透传的附件原始报文，默认空字符串。修改结构化字段后请清空。
    pub raw: String,
    /// 纬度，默认 0。
    pub latitude: f64,
    /// 经度，默认 0。
    pub longitude: f64,
    /// 详细位置信息
    pub address: String,
}
/// 话单消息通话时长描述信息
///
/// # 示例
///
/// ```
/// use nim::MessageCallDuration;
/// let value = MessageCallDuration::default();
/// assert!(value.account_id.is_empty());
/// assert_eq!(value.duration, 0);
/// ```
#[derive(Clone, Debug, Default)]
pub struct MessageCallDuration {
    /// 话单对应成员的账号 ID
    pub account_id: String,
    /// 通话时长, 单位秒
    pub duration: u32,
}
/// 通话消息附件，包含频道、通话状态和参与者时长。
///
/// # 示例
///
/// ```
/// use nim::MessageCallAttachment;
/// let value = MessageCallAttachment::default();
/// assert_eq!(value.r#type, 0);
/// assert!(value.channel_id.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct MessageCallAttachment {
    /// 话单报文，默认空字符串。IM 发送时可留空以根据结构化字段生成，聊天室发送时必须提供非空报文。
    pub raw: String,
    /// 话单类型， 业务自定义，默认 0。
    pub r#type: i32,
    /// 话单频道 ID
    pub channel_id: String,
    /// 通话状态，业务自定义状态，默认 0。
    pub status: i32,
    /// 通话成员时长列表
    pub durations: Vec<MessageCallDuration>,
}
native_enum! {
    /// 通知消息对应的群组或成员变更事件类型。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::MessageNotificationType;
    /// let value = MessageNotificationType::TeamInvite;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum MessageNotificationType {
        /// 群拉人
        #[default]
        TeamInvite = 0,
        /// 群踢人
        TeamKick = 1,
        /// 退出群
        TeamLeave = 2,
        /// 更新群信息
        TeamUpdateTinfo = 3,
        /// 群解散
        TeamDismiss = 4,
        /// 群申请加入通过
        TeamApplyPass = 5,
        /// 移交群主
        TeamOwnerTransfer = 6,
        /// 添加管理员
        TeamAddManager = 7,
        /// 移除管理员
        TeamRemoveManager = 8,
        /// 接受邀请进群
        TeamInviteAccept = 9,
        /// 禁言群成员
        TeamBannedTeamMember = 10,
        /// 超大群群拉人
        SuperTeamInvite = 401,
        /// 超大群 M 群踢人
        SuperTeamKick = 402,
        /// 超大群退出群
        SuperTeamLeave = 403,
        /// 超大群更新群信息
        SuperTeamUpdateTinfo = 404,
        /// 超大群群解散
        SuperTeamDismiss = 405,
        /// 超大群移交群主
        SuperTeamOwnerTransfer = 406,
        /// 超大群添加管理员
        SuperTeamAddManager = 407,
        /// 超大群移除管理员
        SuperTeamRemoveManager = 408,
        /// 超大群禁言群成员
        SuperTeamBannedTeamMember = 409,
        /// 超大群群申请加入通过
        SuperTeamApplyPass = 410,
        /// 超大群接受邀请进群
        SuperTeamInviteAccept = 411,
    }
}
