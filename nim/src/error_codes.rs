/// SDK 公共错误码。每项的数值对应 [`Error::code`](crate::Error::code)。
///
/// 服务端或其他版本 SDK 可能返回未列出的数值，应用应保留通用的错误处理分支。
/// `ErrorCode::Success` 表示原生请求成功，Rust 接口直接返回 `Ok`。
///
/// ```
/// use nim::{Error, ErrorCode};
///
/// fn is_invalid_token(error: &Error) -> bool {
///     error.code == ErrorCode::InvalidToken as u32
/// }
/// assert!(is_invalid_token(&Error { code: 102302, ..Default::default() }));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum ErrorCode {
    /// 未知错误。
    Unknown = 0,
    /// 请求成功。
    Success = 200,
    /// 握手错误。
    Handshake = 201,
    /// 非对称加密算法错误。
    AsymmetricEncryptionAlgorithm = 202,
    /// 对称加密算法错误。
    SymmetricEncryptionAlgorithm = 203,
    /// 握手协议版本需降级。
    HandshakeProtocolVersionNeedFallback = 204,
    /// 请求被服务器暂时禁止。
    RequestTemporaryForbidden = 398,
    /// 服务器单元错误。
    ServerUnitError = 399,
    /// 没有权限。
    Forbidden = 403,
    /// 资源不存在。
    NotFound = 404,
    /// 参数错误。
    ParameterError = 414,
    /// 频率超限。
    RateLimit = 416,
    /// 多端登录被禁止。
    MultiLoginForbidden = 417,
    /// 请求需要重试。
    NeedRetry = 449,
    /// 第三方回调被拒绝。
    CallbackForbidden = 463,
    /// 服务器内部错误。
    ServerInternalError = 500,
    /// 服务器繁忙。
    ServerBusy = 503,
    /// 应用服务不可达。
    AppUnreachable = 511,
    /// 服务不可用。
    ServiceUnavailable = 514,
    /// 协议被黑洞规则过滤。
    ProtocolBlackholeFiltered = 599,
    /// 应用 ID 没有权限调用该协议。
    NoPermission = 997,
    /// 解包错误。
    UnpackError = 998,
    /// 打包错误。
    PackError = 999,
    /// IM 未开通。
    ImDisabled = 101301,
    /// 服务地址非法。
    ServiceAddressInvalid = 101302,
    /// 指定的 App Key 不存在。
    AppKeyNotExist = 101303,
    /// 应用的 Bundle ID 校验失败。
    BundleIdCheckFailed = 101304,
    /// 不支持指定的认证方式。
    IllegalAuthType = 101305,
    /// 用户不存在。
    AccountNotExist = 102404,
    /// 用户已存在。
    AccountAlreadyExist = 102405,
    /// 用户被禁言。
    AccountChatBanned = 102421,
    /// 用户被禁用。
    AccountBanned = 102422,
    /// 用户被拉黑。
    AccountInBlockList = 102426,
    /// 超过最大账号数。
    AccountCountLimit = 102434,
    /// 账号请求需要重试。
    AccountOperationNeedRetry = 102449,
    /// 找不到设备登录记录。
    LoginRecordNotFound = 102301,
    /// 登录令牌无效，请检查账号与令牌是否匹配。
    InvalidToken = 102302,
    /// 机器人账号不得登录。
    RobotNotAllowed = 102303,
    /// 用户资料不存在。
    UserProfileNotExist = 103404,
    /// 用户资料未通过反垃圾检测。
    UserProfileHitAntispam = 103451,
    /// 对方好友超限。
    PeerFriendLimit = 104301,
    /// 好友申请不存在。
    FriendApplicationNotExist = 104302,
    /// 好友不存在。
    FriendNotExist = 104404,
    /// 好友已存在。
    FriendAlreadyExist = 104405,
    /// 不允许对自己进行好友操作。
    SelfFriendOperationNotAllowed = 104429,
    /// 好友超限。
    FriendLimit = 104435,
    /// 好友操作频率超限。
    FriendOperationRateLimit = 104449,
    /// 好友操作未通过反垃圾检测。
    FriendHitAntispam = 104451,
    /// 静音列表超限。
    MuteListLimit = 105435,
    /// 不允许对自己进行静音操作。
    SelfMuteOperationNotAllowed = 105429,
    /// 黑名单超限。
    BlocklistLimit = 106435,
    /// 不允许对自己进行黑名单操作。
    SelfBlocklistOperationNotAllowed = 106429,
    /// 该应用未开启发消息功能。
    MessagingFunctionDisabled = 107410,
    /// 消息命中反垃圾。
    MessageHitAntispam = 107451,
    /// 消息不存在。
    MessageNotExist = 107404,
    /// 不允许撤回发给自己的消息。
    RevokeMessageToSelfNotAllowed = 107429,
    /// 无效的时间范围。
    InvalidTimeRange = 107439,
    /// 不允许撤回第三方业务消息。
    RevokeThirdPartyMessageNotAllowed = 107301,
    /// 由于群成员过多导致标记已读失败，消息发送失败。
    TeamMarkReadFailed = 107302,
    /// 仅允许发送者或管理员撤回消息。
    SenderOrManagerPermissionOnlyRevoke = 107303,
    /// 高优消息超过频控限制。
    HighPriorityMessageRateLimit = 107304,
    /// ACK 消息必须是高优消息。
    AckMessageBeHighPriority = 107305,
    /// 消息 ID 重复。
    DuplicateClientMessageId = 107306,
    /// 短链转长链失败。
    ShortToLongUrlFailed = 107307,
    /// 无效 URL。
    UrlInvalid = 107308,
    /// 时长参数 `duration` 超出范围。
    DurationOutOfRange = 107309,
    /// 获取文件元数据失败。
    GetFileMetaInfoFailed = 107310,
    /// 音频文件大小超限。
    AudioFileSizeLimit = 107311,
    /// 语音转文字超时。
    VoiceToTextTimeout = 107312,
    /// 语音转文字失败。
    VoiceToTextFailed = 107313,
    /// 撤回消息超过时间限制。
    RevokeExceedTimeLimit = 107314,
    /// 不允许撤回指定消息。
    RevokeMessageNotAllowed = 107315,
    /// 强推列表超过上限。
    ForcePushListLimit = 107316,
    /// 群消息已读操作超频。
    TeamMessageReceiptRateLimit = 107317,
    /// 快照不存在。
    SnapshotNotExist = 107318,
    /// PIN 数量超限。
    PinLimit = 107319,
    /// PIN 不存在。
    PinNotExist = 107320,
    /// 快捷评论数量超限。
    QuickCommentLimit = 107321,
    /// PIN 已存在。
    PinAlreadyExist = 107322,
    /// 消息被流控。
    RateLimitForMessagingReached = 107323,
    /// 该应用未开启群消息已读功能。
    TeamReadReceiptFunctionDisabled = 107324,
    /// 该应用未开启单聊消息已读功能。
    P2PReadReceiptFunctionDisabled = 107325,
    /// 该应用未开启快捷评论功能。
    QuickCommentFunctionDisabled = 107326,
    /// 该应用未开启消息 PIN 功能。
    PinFunctionDisabled = 107327,
    /// 不允许删除发给自己的消息。
    DeleteSelfMessageNotAllowed = 107328,
    /// 不是机器人账号。
    NotChatbotAccount = 107329,
    /// 不允许发送方和接收方均无感知。
    MessageSenseRequired = 107330,
    /// 群消息已读功能未开启。
    TeamMessageReadReceiptDisabled = 107331,
    /// 群消息已读记录未找到。
    TeamReadReceiptRecordNotFound = 107332,
    /// 语音转文字功能未开通。
    VoiceToTextFunctionDisabled = 107333,
    /// 云端搜索功能未开通。
    ServerSearchFunctionDisabled = 107334,
    /// 单向删除功能未开通。
    OneWayDeleteFunctionDisabled = 107335,
    /// 更新消息功能未开通。
    DontActivateUpdateMessage = 107341,
    /// 该消息类型不允许更新。
    DontAllowUpdateMessageType = 107342,
    /// 该消息参数不允许更新。
    DontAllowUpdateMessageParameter = 107343,
    /// 不允许更新消息。
    DontAllowUpdateMessage = 107344,
    /// 定向消息不允许单向删除。
    OneWayDeletionNotAllowForTargetMessages = 107338,
    /// 定向列表包含消息发送者。
    SenderCannotIncludedInTargetList = 107339,
    /// 数字人消息不能是定向消息。
    RobotCannotSendTargetMessage = 107340,
    /// 不支持置顶定向消息。
    PinTargetMessageNotAllowed = 107345,
    /// 定向消息不支持回复。
    TargetMessageNotAllowedReply = 107346,
    /// 定向消息不支持快捷评论。
    TargetMessageNotAllowedQuickComment = 107347,
    /// 群不存在。
    TeamNotExist = 108404,
    /// 获取在线人数功能未开启。
    GetOnlineUsersCountDisabled = 108406,
    /// 群全体禁言。
    AllTeamMembersChatBanned = 108423,
    /// 不允许添加群主为管理员。
    AssignTeamOwnerManagerRoleNotAllowed = 108430,
    /// 大容量超大群数量超限。
    ExtendedSuperTeamLimit = 108434,
    /// 创建群组超过上限。
    CreatedTeamLimit = 108435,
    /// 群人数超过上限。
    TeamInvitationLimit = 108437,
    /// 群组信息未通过反垃圾检测。
    TeamHitAntispam = 108451,
    /// 群组请求需要重试。
    TeamOperationNeedRetry = 108449,
    /// 非高级群。
    NotAdvancedTeam = 108302,
    /// 管理员超限。
    TeamManagerLimit = 108303,
    /// 未配置大容量超大群的数量。
    ExtendedSuperTeamLimitNotConfigured = 108304,
    /// 加入群组超过上限。
    JoinedTeamLimit = 108305,
    /// 群普通成员禁言。
    TeamNormalMemberChatBanned = 108306,
    /// 被邀请者非好友关系。
    InvitedAccountNotFriend = 108307,
    /// 拒绝所有入群申请。
    RejectAllTeamApplications = 108308,
    /// 不允许创建超出人数上限的群。
    TeamMembersCountLimit = 108309,
    /// 当前操作者已是群主。
    OperatorAlreadyOwnTeam = 108310,
    /// 超大群服务未开通。
    SuperTeamServiceDisabled = 108311,
    /// 不允许创建大容量超大群。
    CreateExtendedSuperTeamNotAllowed = 108313,
    /// 查询群的数量超限。
    TeamPerQueryLimit = 108314,
    /// 群定向消息功能未开启。
    TargetingMessageForTeamDisabled = 108318,
    /// 超级群定向消息不支持反选。
    InclusiveAsFalseNotAllowedForSuperTeam = 108319,
    /// 超级群定向消息不支持新成员可见。
    CannotMakeSuperTeamMessageVisibleToNewMembers = 108320,
    /// 定向消息成员正选不支持新成员可见。
    CannotAllowTargetedMessagesInclusiveToNewMembers = 108321,
    /// 禁言列表包含非群成员。
    ChatBanListContainNotTeamMember = 109301,
    /// 禁言列表包含操作人。
    ChatBanListContainOperator = 109303,
    /// 禁言列表包含群主。
    ChatBanListContainTeamOwner = 109304,
    /// 不允许操作管理员。
    OperationOnTeamManagerNotAllowed = 109305,
    /// 没有群邀请权限。
    NoTeamInvitePermission = 109306,
    /// 群主不允许退群。
    TeamOwnerQuitNotAllowed = 109307,
    /// 群被踢列表包含群主。
    TeamOwnerInKickList = 109308,
    /// 不允许邀请机器人账号进群。
    InviteRobotAccountNotAllowed = 109309,
    /// 被踢的群成员列表中包含操作者。
    KickOperatorNotAllowed = 109310,
    /// 群成员已存在。
    TeamMemberAlreadyExist = 109311,
    /// 不允许操作自己。
    TeamMemberCanNotModifySelf = 109312,
    /// 群邀请或申请记录不存在。
    TeamInvitationOrApplicationNotExist = 109313,
    /// 不允许操作群主。
    OperationOnTeamOwnerNotAllowed = 109314,
    /// 群成员不存在。
    TeamMemberNotExist = 109404,
    /// 群成员被禁言。
    TeamMemberChatBanned = 109424,
    /// 仅允许群主操作。
    TeamOwnerOperationPermissionRequired = 109427,
    /// 仅允许群主或管理员操作。
    TeamOwnerOrManagerOperationPermissionRequired = 109432,
    /// 并发操作群成员失败。
    TeamMemberConcurrentOperationFailed = 109449,
    /// 群成员信息未通过反垃圾检测。
    TeamMemberHitAntispam = 109451,
    /// 强推列表包含非定向成员。
    ForcedPushListIncludesNonTargetedAccounts = 109318,
    /// 会话所属账号不唯一。
    AccountsForConversationsNotUnique = 110301,
    /// 会话和账号不匹配。
    ConversationAndAccountMismatch = 110302,
    /// 会话置顶数量超限。
    ConversationStickTopLimit = 110303,
    /// 会话所属会话分组数量超限。
    ConversationBelongedGroupLimit = 110304,
    /// 当前会话未置顶。
    ConversationIsNotStickTop = 110305,
    /// 置顶功能未开通。
    StickTopDisabled = 110306,
    /// 会话不存在。
    ConversationNotExist = 110404,
    /// 会话请求需要重试。
    ConversationOperationNeedRetry = 110449,
    /// 广播通知未开启。
    BroadcastingNotificationDisabled = 111410,
    /// 广播通知不存在。
    BroadcastingNotificationNotExist = 111404,
    /// 获取有效的聊天室连接地址失败。
    GetChatroomLinkFailed = 113304,
    /// IM 连接状态异常。
    ImConnectionAbnormal = 113305,
    /// 聊天室不存在。
    ChatroomNotExist = 113404,
    /// 聊天室已关闭。
    ChatroomClosed = 113406,
    /// 聊天室重复操作。
    ChatroomRepeatedOperation = 113409,
    /// 聊天室服务未开通。
    ChatroomServiceDisabled = 113410,
    /// 聊天室全体禁言。
    AllChatroomMembersChatBanned = 113423,
    /// 聊天室信息命中反垃圾。
    ChatroomInfoHitAntispam = 113451,
    /// 非法的聊天室鉴权方式。
    ChatroomIllegalAuthType = 113306,
    /// 参数与现有聊天室属性一致，无需更新。
    IdenticalFieldValues = 113307,
    /// 仅允许聊天室管理员操作。
    ChatroomManagerOperationRequired = 113428,
    /// 聊天室数量超过限制。
    ChatroomCountLimit = 113434,
    /// 聊天室成员进出通知功能未开启。
    NotificationForMemberInOutChatroomDisabled = 113308,
    /// 聊天室被临时禁言。
    ChatroomTempChatBanned = 113301,
    /// 聊天室标签成员被禁言。
    ChatroomTaggedMembersChatBanned = 113302,
    /// 聊天室正在关闭，禁止开启。
    ChatroomClosing = 113303,
    /// 广播通知命中反垃圾。
    ChatroomBroadcastingNotificationHitAntispam = 113309,
    /// 广播通知服务未开启。
    ChatroomBroadcastingNotificationDisabled = 113310,
    /// 聊天室成员不存在。
    ChatroomMemberNotExist = 114404,
    /// 聊天室成员重复操作。
    ChatroomMemberRepeatedOperation = 114405,
    /// 聊天室成员禁言。
    ChatroomMemberChatBanned = 114421,
    /// 账号在聊天室黑名单中。
    AccountInChatroomBlockList = 114426,
    /// 仅允许聊天室所有者操作。
    ChatroomOwnerOperationPermissionRequired = 114427,
    /// 聊天室成员操作列表包含操作者。
    OperatorInChatroomMemberOperationList = 114429,
    /// 仅允许聊天室所有者或管理员操作。
    ChatroomOwnerOrManagerOperationPermissionRequired = 114432,
    /// 聊天室成员数量超限。
    ChatroomMemberLimit = 114437,
    /// 并发操作聊天室成员失败。
    ChatroomMemberConcurrentOperationFailed = 114449,
    /// 聊天室成员命中反垃圾。
    ChatroomMemberInfoHitAntispam = 114451,
    /// 聊天室成员已删除。
    ChatroomMemberAlreadyDeleted = 114408,
    /// 目标账号在禁言或黑名单列表中。
    ChatroomMemberInBlocklistChatBannedList = 114301,
    /// 匿名成员禁止操作。
    AnonymousMemberOperationForbidden = 114303,
    /// 目标成员账号不在线。
    ChatroomTargetMemberOffline = 114304,
    /// 会话分组不存在。
    ConversationGroupNotExist = 116404,
    /// 会话分组数量超限。
    ConversationGroupLimit = 116435,
    /// 会话分组中的会话数量超限。
    ConversationsInGroupLimit = 116437,
    /// 收藏数量超限。
    CollectionLimit = 189301,
    /// 收藏不存在。
    CollectionNotExist = 189302,
    /// 并发操作收藏失败。
    CollectionConcurrentOperationFailed = 189449,
    /// 客户端反垃圾文件没有发生变化。
    ClientAntispamFileNoChange = 189303,
    /// 客户端反垃圾文件大小超限。
    ClientAntispamFileSizeLimit = 189304,
    /// 流式输出已停止。
    StreamOutputStopped = 189318,
    /// 流式输出已完成。
    StreamOutputGenerated = 189319,
    /// 流式输出异常中断。
    StreamOutputAborted = 189320,
    /// 非流式消息无法中断。
    InterruptionRejected = 189321,
    /// SDK 内部错误，包括原生库加载失败。
    Internal = 190001,
    /// 当前状态不允许此操作，例如在登录尚未完成时再次登录。
    IllegalState = 190002,
    /// 调用时机或顺序错误，例如客户端尚未初始化或聊天室实例不存在。
    Misuse = 191001,
    /// 操作已取消，例如客户端关闭时请求尚未完成。
    Cancelled = 191002,
    /// 回调失败。
    CallbackFailed = 191003,
    /// 调用参数无效，例如账号为空或文本包含 NUL 字符。
    InvalidParameter = 191004,
    /// 超时。
    Timeout = 191005,
    /// 资源不存在。
    ResourceNotExist = 191006,
    /// 资源已存在。
    ResourceAlreadyExist = 191007,
    /// 连接错误。
    ConnectFailed = 192001,
    /// 连接超时。
    ConnectTimeout = 192002,
    /// 连接断开。
    Disconnected = 192003,
    /// 协议超时。
    ProtocolTimeout = 192004,
    /// 协议发送失败。
    ProtocolSendFailed = 192005,
    /// 请求失败。
    RequestFailed = 192006,
    /// 连接被取消。
    ConnectCancelled = 192007,
    /// 数据库打开失败。
    DatabaseOpenFailed = 193001,
    /// 数据库升级失败。
    DatabaseUpgradeFailed = 193002,
    /// 数据库写入失败。
    DatabaseWriteFailed = 193003,
    /// 数据库读取失败。
    DatabaseReadFailed = 193004,
    /// 文件不存在。
    FileNotFound = 194001,
    /// 文件创建失败。
    FileCreateFailed = 194002,
    /// 文件打开失败。
    FileOpenFailed = 194003,
    /// 文件写入失败。
    FileWriteFailed = 194004,
    /// 文件读取失败。
    FileReadFailed = 194005,
    /// 文件上传失败。
    FileUploadFailed = 194006,
    /// 文件下载失败。
    FileDownloadFailed = 194007,
    /// 内容未通过客户端反垃圾检测。
    ClientAntispam = 195001,
    /// 内容未通过云端反垃圾检测。
    ServerAntispam = 195002,
    /// 信令房间已存在。
    SignallingRoomExist = 118301,
    /// 邀请已经被接受。
    SignallingInviteAccepted = 118302,
    /// 信令成员不存在。
    SignallingMemberNotExist = 118303,
    /// 信令成员已存在。
    SignallingMemberAlreadyExist = 118304,
    /// 信令成员已存在且设备 ID 不一致。
    SignallingMemberAlreadyExistAndDeviceIdNotUnique = 118305,
    /// UID 不唯一。
    SignallingUidNotUnique = 118306,
    /// 邀请已经被拒绝。
    SignallingInviteRejected = 118307,
    /// 信令成员不在线，但推送可达。
    SignallingMemberOfflineButPushReachable = 118308,
    /// 信令成员不在线，且推送不可达。
    SignallingMemberOfflineAndPushNotReachable = 118309,
    /// 邀请不存在。
    SignallingInviteNotExist = 118310,
    /// 房间不存在。
    SignallingRoomNotExist = 118404,
    /// 房间成员数量超限。
    SignallingRoomMemberLimit = 118437,
    /// 信令服务未开通。
    SignallingServiceDisabled = 118410,
}
