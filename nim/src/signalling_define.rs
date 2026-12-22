native_enum! {
    /// 信令频道类型，区分音频、视频和自定义业务。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::SignallingChannelType;
    /// let value = SignallingChannelType::Unknown;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum SignallingChannelType {
        /// 未知频道类型
        #[default]
        Unknown = 0,
        /// 音频频道
        Audio = 1,
        /// 视频频道
        Video = 2,
        /// 自定义频道
        Custom = 3,
    }
}
/// 信令的离线保存、未读计数及本人 UID 配置。
///
/// # 示例
///
/// ```
/// use nim::SignallingConfig;
/// let value = SignallingConfig::default();
/// assert!(!value.offline_enabled);
/// assert!(!value.unread_enabled);
/// ```
#[derive(Clone, Debug, Default)]
pub struct SignallingConfig {
    /// 是否需要存离线消息，默认 false。
    pub offline_enabled: bool,
    /// 是否需要计未读，默认 false。
    pub unread_enabled: bool,
    /// 用户 UID
    pub self_uid: Option<i64>,
}
/// 消息推送相关配置
///
/// # 示例
///
/// ```
/// use nim::SignallingPushConfig;
/// let value = SignallingPushConfig::default();
/// assert!(!value.push_enabled);
/// assert!(value.push_title.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct SignallingPushConfig {
    /// 是否需要推送，默认 false。
    pub push_enabled: bool,
    /// 推送标题
    pub push_title: Option<String>,
    /// 推送文案
    pub push_content: Option<String>,
    /// 推送数据
    pub push_payload: Option<String>,
    /// 是否使用接收方的好友备注渲染推送标题，默认 false；非空 pushTitle 优先
    pub push_nick_enabled: bool,
}
/// 音视频相关配置
///
/// # 示例
///
/// ```
/// use nim::SignallingRtcConfig;
/// let value = SignallingRtcConfig::default();
/// assert!(value.rtc_channel_name.is_none());
/// assert!(value.rtc_token_ttl.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct SignallingRtcConfig {
    /// 云信音视频房间频道名称
    pub rtc_channel_name: Option<String>,
    /// 音视频房间 token 过期时间
    pub rtc_token_ttl: Option<u32>,
    /// JSON 格式字符串，音视频 SDK 相关参数，IM 信令仅透传相关参数
    pub rtc_params: Option<String>,
}
/// 信令呼叫参数
///
/// # 示例
///
/// ```
/// use nim::SignallingCallParams;
/// let value = SignallingCallParams::default();
/// assert!(value.callee_account_id.is_empty());
/// assert!(value.request_id.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct SignallingCallParams {
    /// 被呼叫者账号 ID
    pub callee_account_id: String,
    /// 请求 ID，可以用 UUID 实现
    pub request_id: String,
    /// 频道类型，默认 Unknown。
    pub channel_type: SignallingChannelType,
    /// 频道名称，建议使用与业务有相关场景的名称，便于页面显示
    pub channel_name: Option<String>,
    /// 频道相关扩展字段，长度限制 4096，跟频道绑定，JSON 格式
    pub channel_extension: Option<String>,
    /// 服务器扩展字段，长度限制 4096，JSON 格式
    pub server_extension: Option<String>,
    /// 信令相关配置
    pub signalling_config: Option<SignallingConfig>,
    /// 推送相关配置
    pub push_config: Option<SignallingPushConfig>,
    /// 音视频相关参数配置
    pub rtc_config: Option<SignallingRtcConfig>,
}
/// 信令频道信息
///
/// # 示例
///
/// ```
/// use nim::SignallingChannelInfo;
/// let value = SignallingChannelInfo::default();
/// assert!(value.channel_id.is_empty());
/// assert_eq!(value.channel_type, nim::SignallingChannelType::Unknown);
/// ```
#[derive(Clone, Debug, Default)]
pub struct SignallingChannelInfo {
    /// 信令频道 ID，唯一标识了该频道房间，后续主要以该字段作为请求标识
    pub channel_id: String,
    /// 频道类型
    pub channel_type: SignallingChannelType,
    /// 信令频道名称，如果请求时不传，则该字段为空
    pub channel_name: Option<String>,
    /// 频道相关扩展字段，长度限制 4096，JSON 格式
    pub channel_extension: Option<String>,
    /// 频道房间创建时间，默认 0。
    pub create_time: i64,
    /// 频道房间过期时间，默认 0。
    pub expire_time: i64,
    /// 创建者账号 ID
    pub creator_account_id: String,
    /// 频道是否有效，默认 false。
    pub channel_valid: bool,
}
/// 信令房间用户信息
///
/// # 示例
///
/// ```
/// use nim::SignallingMember;
/// let value = SignallingMember::default();
/// assert!(value.account_id.is_empty());
/// assert_eq!(value.uid, 0);
/// ```
#[derive(Clone, Debug, Default)]
pub struct SignallingMember {
    /// 成员账号 ID
    pub account_id: String,
    /// 成员 UID，默认 0。
    pub uid: i64,
    /// 用户加入信令频道房间时间，默认 0。
    pub join_time: i64,
    /// 用户信令频道房间过期时间，默认 0。
    pub expire_time: i64,
    /// 成员操作的设备 ID
    pub device_id: String,
}
/// 信令房间相关信息
///
/// # 示例
///
/// ```
/// use nim::SignallingRoomInfo;
/// let value = SignallingRoomInfo::default();
/// assert!(value.members.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct SignallingRoomInfo {
    /// 频道房间相关信息
    pub channel_info: SignallingChannelInfo,
    /// 成员列表信息
    pub members: Vec<SignallingMember>,
}
/// 音视频房间信息
///
/// # 示例
///
/// ```
/// use nim::SignallingRtcInfo;
/// let value = SignallingRtcInfo::default();
/// assert!(value.rtc_token.is_none());
/// assert!(value.rtc_token_ttl.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct SignallingRtcInfo {
    /// 进入音视频对应的 token
    pub rtc_token: Option<String>,
    /// 音视频房间 token 过期时间
    pub rtc_token_ttl: Option<u32>,
    /// JSON 格式字符串，音视频SDK相关参数，IM 信令仅透传相关参数
    pub rtc_params: Option<String>,
}
/// 呼叫回包
///
/// # 示例
///
/// ```
/// use nim::SignallingCallResult;
/// let value = SignallingCallResult::default();
/// assert!(value.rtc_info.is_none());
/// assert_eq!(value.call_status, 0);
/// ```
#[derive(Clone, Debug, Default)]
pub struct SignallingCallResult {
    /// 频道房间相关信息
    pub room_info: SignallingRoomInfo,
    /// 音视频房间相关信息
    pub rtc_info: Option<SignallingRtcInfo>,
    /// 呼叫状态，默认 0。
    pub call_status: i32,
}
/// 呼叫建立请求参数，包括接收方进入频道房间相关信息，以及接受方需要的相关音视频房间信息
///
/// # 示例
///
/// ```
/// use nim::SignallingCallSetupParams;
/// let value = SignallingCallSetupParams::default();
/// assert!(value.channel_id.is_empty());
/// assert!(value.caller_account_id.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct SignallingCallSetupParams {
    /// 信令频道 ID，唯一标识了该频道房间
    pub channel_id: String,
    /// 接受的呼叫者账号 ID
    pub caller_account_id: String,
    /// 请求 ID，可以用 UUID 实现
    pub request_id: String,
    /// 服务器扩展字段，长度限制 4096，JSON 格式
    pub server_extension: Option<String>,
    /// 信令相关配置
    pub signalling_config: Option<SignallingConfig>,
    /// 音视频相关参数配置
    pub rtc_config: Option<SignallingRtcConfig>,
}
/// 接受呼叫请求回包
///
/// # 示例
///
/// ```
/// use nim::SignallingCallSetupResult;
/// let value = SignallingCallSetupResult::default();
/// assert!(value.rtc_info.is_none());
/// assert!(value.call_status.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct SignallingCallSetupResult {
    /// 频道房间相关信息
    pub room_info: SignallingRoomInfo,
    /// 音视频房间相关信息
    pub rtc_info: Option<SignallingRtcInfo>,
    /// 呼叫状态
    pub call_status: Option<u32>,
}
/// 加入信令房间请求参数
///
/// # 示例
///
/// ```
/// use nim::SignallingJoinParams;
/// let value = SignallingJoinParams::default();
/// assert!(value.channel_id.is_empty());
/// assert!(value.server_extension.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct SignallingJoinParams {
    /// 信令频道 ID，唯一标识了该频道房间
    pub channel_id: String,
    /// 服务器扩展字段，长度限制 4096
    pub server_extension: Option<String>,
    /// 信令相关配置
    pub signalling_config: Option<SignallingConfig>,
    /// 音视频相关参数配置
    pub rtc_config: Option<SignallingRtcConfig>,
}
/// 加入信令房间结果
///
/// # 示例
///
/// ```
/// use nim::SignallingJoinResult;
/// let value = SignallingJoinResult::default();
/// assert!(value.rtc_info.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct SignallingJoinResult {
    /// 信令房间相关信息
    pub room_info: SignallingRoomInfo,
    /// 音视频房间相关信息
    pub rtc_info: Option<SignallingRtcInfo>,
}
/// 邀请成员加入信令房间请求参数
///
/// # 示例
///
/// ```
/// use nim::SignallingInviteParams;
/// let value = SignallingInviteParams::default();
/// assert!(value.channel_id.is_empty());
/// assert!(value.invitee_account_id.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct SignallingInviteParams {
    /// 信令频道 ID，唯一标识了该频道房间
    pub channel_id: String,
    /// 被邀请者账号 ID
    pub invitee_account_id: String,
    /// 请求 ID，可以用 UUID 实现
    pub request_id: String,
    /// 服务器扩展字段，长度限制 4096，JSON 格式
    pub server_extension: Option<String>,
    /// 信令相关配置
    pub signalling_config: Option<SignallingConfig>,
    /// 推送相关配置
    pub push_config: Option<SignallingPushConfig>,
}
/// 取消之前的邀请成员加入信令房间请求参数
///
/// # 示例
///
/// ```
/// use nim::SignallingCancelInviteParams;
/// let value = SignallingCancelInviteParams::default();
/// assert!(value.channel_id.is_empty());
/// assert!(value.invitee_account_id.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct SignallingCancelInviteParams {
    /// 信令频道 ID，唯一标识了该频道房间
    pub channel_id: String,
    /// 被邀请者账号 ID
    pub invitee_account_id: String,
    /// 请求 ID，可以用 UUID 实现
    pub request_id: String,
    /// 服务器扩展字段，长度限制 4096
    pub server_extension: Option<String>,
    /// 是否存离线，true 表示存离线，false 表示不存离线，默认 false。
    pub offline_enabled: bool,
    /// 推送相关配置 SDK 10.9.10
    pub push_config: Option<SignallingPushConfig>,
}
/// 拒绝别人邀请加入信令房间请求参数
///
/// # 示例
///
/// ```
/// use nim::SignallingRejectInviteParams;
/// let value = SignallingRejectInviteParams::default();
/// assert!(value.channel_id.is_empty());
/// assert!(value.inviter_account_id.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct SignallingRejectInviteParams {
    /// 信令频道 ID，唯一标识了该频道房间
    pub channel_id: String,
    /// 邀请者账号 ID
    pub inviter_account_id: String,
    /// 请求 ID，可以用 UUID 实现
    pub request_id: String,
    /// 服务器扩展字段，长度限制 4096
    pub server_extension: Option<String>,
    /// 是否存离线，true 表示存离线，false 表示不存离线，默认 false。
    pub offline_enabled: bool,
}
/// 拒绝别人邀请加入信令房间请求参数
///
/// # 示例
///
/// ```
/// use nim::SignallingAcceptInviteParams;
/// let value = SignallingAcceptInviteParams::default();
/// assert!(value.channel_id.is_empty());
/// assert!(value.inviter_account_id.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct SignallingAcceptInviteParams {
    /// 信令频道 ID，唯一标识了该频道房间
    pub channel_id: String,
    /// 邀请者账号 ID
    pub inviter_account_id: String,
    /// 请求 ID，可以用 UUID 实现
    pub request_id: String,
    /// 服务器扩展字段，长度限制 4096
    pub server_extension: Option<String>,
    /// 是否存离线，true 表示存离线，false 表示不存离线，默认 false。
    pub offline_enabled: bool,
}
native_enum! {
    /// 信令频道事件类型
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::SignallingEventType;
    /// let value = SignallingEventType::Unknown;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum SignallingEventType {
        /// 未知
        #[default]
        Unknown = 0,
        /// 关闭信令频道房间
        Close = 1,
        /// 加入信令频道房间
        Join = 2,
        /// 邀请加入信令频道房间
        Invite = 3,
        /// 取消邀请加入信令频道房间
        CancelInvite = 4,
        /// 拒绝邀请
        Reject = 5,
        /// 接受邀请
        Accept = 6,
        /// 离开信令频道房间
        Leave = 7,
        /// 自定义控制命令
        Control = 8,
        /// 被服务器踢出
        Kick = 9,
    }
}
/// 信令事件
///
/// # 示例
///
/// ```
/// use nim::SignallingEvent;
/// let value = SignallingEvent::default();
/// assert_eq!(value.event_type, nim::SignallingEventType::Unknown);
/// assert!(value.operator_account_id.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct SignallingEvent {
    /// 信令频道事件类型
    pub event_type: SignallingEventType,
    /// 信令频道房间相关信息
    pub channel_info: SignallingChannelInfo,
    /// 操作者 ID
    pub operator_account_id: String,
    /// 服务器扩展字段，长度限制 4096
    pub server_extension: Option<String>,
    /// 操作的时间点
    pub time: u64,
    /// 被邀请者账号 ID，以下场景包含该字段 - 邀请加入信令频道房间 - 取消邀请加入信令频道房间
    pub invitee_account_id: Option<String>,
    /// 邀请者账号 ID，以下场景包含该字段 - 对方拒绝邀请， - 对方接受邀请
    pub inviter_account_id: Option<String>,
    /// 本次请求发起产生的请求 ID, 以下场景包含该字段 - 邀请加入信令房间 - 拒绝邀请 - 接受邀请 - 取消邀请
    pub request_id: String,
    /// 推送相关配置，以下场景包含该字段，可能为空，依赖于发起方 - 邀请加入信令房间
    pub push_config: Option<SignallingPushConfig>,
    /// 是否需要计未读 - true：需要 - false：不需要，默认 false。
    pub unread_enabled: bool,
    /// 成员信息 - 加入房间事件包括该信息
    pub member: Option<SignallingMember>,
}
/// 信令服务。客户端未初始化时返回 191001。异步请求在关闭时取消等待，丢弃 Future 不会撤销已提交的原生操作。
///
/// # 示例
///
/// ```no_run
/// fn get() -> nim::Result<nim::SignallingService> {
///     nim::Client::signalling_service()
/// }
/// ```
#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct SignallingService;
