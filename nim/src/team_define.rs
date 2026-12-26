use crate::*;
/// 创建群组时指定的群资料、人数上限和管理权限。
///
/// # 示例
///
/// ```
/// use nim::CreateTeamParams;
/// let value = CreateTeamParams::default();
/// assert!(value.name.is_empty());
/// assert_eq!(value.team_type, nim::TeamType::Normal);
/// ```
#[derive(Clone, Debug)]
pub struct CreateTeamParams {
    /// 群组名称
    pub name: String,
    /// 群组类型，默认 Normal。
    pub team_type: TeamType,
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
    /// 申请入群模式, 入群验证方式，默认 Apply。
    pub join_mode: TeamJoinMode,
    /// 被邀请人入群模式, 被邀请人的同意方式，默认 Auth。
    pub agree_mode: TeamAgreeMode,
    /// 群组邀请模式, 谁可以邀请他人入群，默认 Manager。
    pub invite_mode: TeamInviteMode,
    /// 群组资料修改模式, 谁可以修改群组资料，默认 Manager。
    pub update_info_mode: TeamUpdateInfoMode,
    /// 群组扩展字段修改模式, 谁可以修改群组扩展，默认 Manager。
    pub update_extension_mode: TeamUpdateExtensionMode,
    /// 群禁言状态，默认 None。
    pub chat_banned_mode: TeamChatBannedMode,
}
impl Default for CreateTeamParams {
    fn default() -> Self {
        Self {
            name: Default::default(),
            team_type: TeamType::Normal,
            member_limit: Default::default(),
            intro: Default::default(),
            announcement: Default::default(),
            avatar: Default::default(),
            server_extension: Default::default(),
            join_mode: TeamJoinMode::Apply,
            agree_mode: Default::default(),
            invite_mode: Default::default(),
            update_info_mode: Default::default(),
            update_extension_mode: Default::default(),
            chat_banned_mode: Default::default(),
        }
    }
}
/// 群组基本资料、成员规模、加入方式和管理权限。
///
/// # 示例
///
/// ```
/// use nim::Team;
/// let value = Team::default();
/// assert!(value.team_id.is_empty());
/// assert_eq!(value.team_type, nim::TeamType::Normal);
/// ```
#[derive(Clone, Debug)]
pub struct Team {
    /// 群组ID
    pub team_id: String,
    /// 群组类型，默认 Normal。
    pub team_type: TeamType,
    /// 群组名称
    pub name: String,
    /// 群组创建者/拥有者 ID
    pub owner_account_id: String,
    /// 群组人数上限，默认 0。
    pub member_limit: u32,
    /// 群组当前人数，默认 0。
    pub member_count: u32,
    /// 群组创建时间，默认 0。
    pub create_time: u64,
    /// 群组更新时间，默认 0。
    pub update_time: u64,
    /// 群组介绍
    pub intro: Option<String>,
    /// 群组公告
    pub announcement: Option<String>,
    /// 群组头像
    pub avatar: Option<String>,
    /// 服务端扩展字段
    pub server_extension: Option<String>,
    /// 客户自定义扩展, 由openApi设置
    pub customer_extension: Option<String>,
    /// 申请入群模式, 入群验证方式，默认 Apply。
    pub join_mode: TeamJoinMode,
    /// 被邀请人入群模式, 被邀请人的同意方式，默认 Auth。
    pub agree_mode: TeamAgreeMode,
    /// 群组邀请模式, 谁可以邀请他人入群，默认 Manager。
    pub invite_mode: TeamInviteMode,
    /// 群组资料修改模式, 谁可以修改群组资料，默认 Manager。
    pub update_info_mode: TeamUpdateInfoMode,
    /// 群组扩展字段修改模式, 谁可以修改群组扩展，默认 Manager。
    pub update_extension_mode: TeamUpdateExtensionMode,
    /// 群禁言状态，默认 None。
    pub chat_banned_mode: TeamChatBannedMode,
    /// 是否为自己所在且有效的群, 群存在且我在群组中，默认 true。
    pub is_valid_team: bool,
    /// 单纯表示群组是否有效 SDK 10.9.1，默认 true。
    pub is_team_effective: bool,
    /// 是否为讨论组 SDK 10.9.60，默认 false。
    pub is_discussion: bool,
    /// 群组属性位标志，供 SDK 内部使用，默认 0。
    pub bits: u32,
    /// 当前用户在该群的成员时间戳，供 SDK 内部使用。
    pub team_member_time: Option<u64>,
}
impl Default for Team {
    fn default() -> Self {
        Self {
            team_id: Default::default(),
            team_type: TeamType::Normal,
            name: Default::default(),
            owner_account_id: Default::default(),
            member_limit: Default::default(),
            member_count: Default::default(),
            create_time: Default::default(),
            update_time: Default::default(),
            intro: Default::default(),
            announcement: Default::default(),
            avatar: Default::default(),
            server_extension: Default::default(),
            customer_extension: Default::default(),
            join_mode: TeamJoinMode::Apply,
            agree_mode: Default::default(),
            invite_mode: Default::default(),
            update_info_mode: Default::default(),
            update_extension_mode: Default::default(),
            chat_banned_mode: Default::default(),
            is_valid_team: true,
            is_team_effective: true,
            is_discussion: Default::default(),
            bits: Default::default(),
            team_member_time: Default::default(),
        }
    }
}
/// 创建群组后返回的群资料及邀请失败的账号列表。
///
/// # 示例
///
/// ```
/// use nim::CreateTeamResult;
/// let value = CreateTeamResult::default();
/// assert!(value.failed_list.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct CreateTeamResult {
    /// 被创建的群组信息
    pub team: Team,
    /// 被邀请成员失败列表
    pub failed_list: Vec<String>,
}
/// 更新群组资料、入群方式或管理权限的参数。
///
/// # 示例
///
/// ```
/// use nim::UpdateTeamInfoParams;
/// let value = UpdateTeamInfoParams::default();
/// assert!(value.name.is_none());
/// assert!(value.member_limit.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct UpdateTeamInfoParams {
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
}
/// 邀请成员入群时提交的账号列表、附言和扩展信息。
///
/// # 示例
///
/// ```
/// use nim::TeamInviteParams;
/// let value = TeamInviteParams::default();
/// assert!(value.invitee_account_ids.is_empty());
/// assert!(value.postscript.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct TeamInviteParams {
    /// 被邀请加入群的成员账号列表, 为 Null || size 为 0, 返回参数错误
    pub invitee_account_ids: Vec<String>,
    /// 邀请入群的附言
    pub postscript: Option<String>,
    /// 本次邀请的业务扩展。普通群和超大群均支持，服务端限制为 512 个字符，无须使用 JSON。
    pub server_extension: Option<String>,
}
/// 本次申请入群、审批申请或响应邀请时提交的内容。SDK 10.11.25 起支持。
///
/// `None` 和空字符串均表示未填写。不会自动沿用原申请或邀请中的值。
///
/// ```
/// use nim::TeamJoinActionParams;
///
/// let params = TeamJoinActionParams {
///     server_extension: Some("source=qr".into()),
///     ..Default::default()
/// };
/// assert!(params.postscript.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct TeamJoinActionParams {
    /// 本次操作的附言。
    pub postscript: Option<String>,
    /// 原样透传的业务扩展，无须使用 JSON。普通群和超大群均支持，服务端限制为 512 个字符。
    pub server_extension: Option<String>,
}
native_enum! {
    /// 群申请、群邀请及其处理动作的类型。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::TeamJoinActionType;
    /// let value = TeamJoinActionType::Application;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum TeamJoinActionType {
        /// 申请入群
        #[default]
        Application = 0,
        /// 管理拒绝申请入群
        RejectApplication = 1,
        /// 邀请入群
        Invitation = 2,
        /// 成员拒绝邀请入群
        RejectInvitation = 3,
        /// 管理同意申请入群 SDK 10.9.70
        AcceptApplication = 4,
        /// 同意邀请入群 SDK 10.9.70
        AcceptInvitation = 5,
    }
}
native_enum! {
    /// 群申请或邀请的处理状态。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::TeamJoinActionStatus;
    /// let value = TeamJoinActionStatus::Init;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum TeamJoinActionStatus {
        /// 未处理
        #[default]
        Init = 0,
        /// 已同意
        Agreed = 1,
        /// 已拒绝
        Rejected = 2,
        /// 已过期
        Expired = 3,
    }
}
/// 群申请或邀请记录，包含操作双方、处理状态和已读标记。
///
/// # 示例
///
/// ```
/// use nim::TeamJoinActionInfo;
/// let value = TeamJoinActionInfo::default();
/// assert_eq!(value.action_type, nim::TeamJoinActionType::Application);
/// assert!(value.team_id.is_empty());
/// ```
#[derive(Clone, Debug)]
pub struct TeamJoinActionInfo {
    /// 入群操作类型，默认 Application。
    pub action_type: TeamJoinActionType,
    /// 群组ID
    pub team_id: String,
    /// 群组类型，默认 Normal。
    pub team_type: TeamType,
    /// 申请者账号
    pub operator_account_id: String,
    /// 申请入群的附言
    pub postscript: Option<String>,
    /// 申请时间，默认 0。
    pub timestamp: u64,
    /// 操作状态，默认 Init。
    pub action_status: TeamJoinActionStatus,
    /// 服务端随本条入群操作记录下发的业务扩展。
    pub server_extension: Option<String>,
    /// 是否已读 SDK 10.9.20，默认 false。
    pub read: bool,
    /// 申请来源账号，开启 BasicOption 中 enableCloudTeamJoinActionInfo 配置生效 SDK 10.9.70
    pub from_account_id: String,
    /// 目标的唯一 ID，开启 BasicOption 中 enableCloudTeamJoinActionInfo 配置生效 SDK 10.9.70
    pub target_account_id: String,
    /// 申请的唯一 ID，开启 BasicOption 中 enableCloudTeamJoinActionInfo 配置生效 SDK 10.9.70
    pub server_id: String,
    /// 申请更新时间，开启 BasicOption 中 enableCloudTeamJoinActionInfo 配置生效 SDK 10.9.70，默认 0。
    pub update_timestamp: u64,
    /// 附言历史，开启 BasicOption 中 enableCloudTeamJoinActionInfo 配置生效 SDK 10.9.70
    pub postscript_history: Vec<Postscript>,
}
impl Default for TeamJoinActionInfo {
    fn default() -> Self {
        Self {
            action_type: Default::default(),
            team_id: Default::default(),
            team_type: TeamType::Normal,
            operator_account_id: Default::default(),
            postscript: Default::default(),
            timestamp: Default::default(),
            action_status: Default::default(),
            server_extension: Default::default(),
            read: Default::default(),
            from_account_id: Default::default(),
            target_account_id: Default::default(),
            server_id: Default::default(),
            update_timestamp: Default::default(),
            postscript_history: Default::default(),
        }
    }
}
native_enum! {
    /// 用户在群内的角色，区分普通成员、群主和管理员。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::TeamMemberRole;
    /// let value = TeamMemberRole::Normal;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum TeamMemberRole {
        /// 普通成员
        #[default]
        Normal = 0,
        /// 群组拥有者
        Owner = 1,
        /// 群组管理员
        Manager = 2,
    }
}
/// 修改本人在群内的昵称、扩展信息及内容安全检测设置。
///
/// # 示例
///
/// ```
/// use nim::UpdateSelfMemberInfoParams;
/// let value = UpdateSelfMemberInfoParams::default();
/// assert!(value.team_nick.is_none());
/// assert!(value.server_extension.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct UpdateSelfMemberInfoParams {
    /// 设置的群昵称
    pub team_nick: Option<String>,
    /// 设置的群成员扩展字段
    pub server_extension: Option<String>,
    /// 昵称相关的安全配置 SDK 10.9.30
    pub antispam_config: Option<AntispamConfig>,
}
/// 更新群成员昵称参数 SDK 10.9.30
///
/// # 示例
///
/// ```
/// use nim::UpdateMemberNickParams;
/// let value = UpdateMemberNickParams::default();
/// assert!(value.account_id.is_empty());
/// assert!(value.team_nick.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct UpdateMemberNickParams {
    /// 群成员 ID
    pub account_id: String,
    /// 昵称
    pub team_nick: String,
    /// 昵称相关的安全配置
    pub antispam_config: Option<AntispamConfig>,
}
native_enum! {
    /// 查询群成员时用于筛选成员身份的角色范围。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::TeamMemberRoleQueryType;
    /// let value = TeamMemberRoleQueryType::All;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum TeamMemberRoleQueryType {
        /// 所有成员
        #[default]
        All = 0,
        /// 群组管理员(包括群主)
        Manager = 1,
        /// 普通成员
        Normal = 2,
    }
}
/// 按角色和禁言状态分页查询群成员的条件。
///
/// # 示例
///
/// ```
/// use nim::TeamMemberQueryOption;
/// let value = TeamMemberQueryOption::default();
/// assert_eq!(value.role_query_type, nim::TeamMemberRoleQueryType::All);
/// assert!(!value.only_chat_banned);
/// ```
#[derive(Clone, Debug)]
pub struct TeamMemberQueryOption {
    /// 群成员类型，默认 All。
    pub role_query_type: TeamMemberRoleQueryType,
    /// 是否只返回聊天禁言成员列表，默认 false。
    pub only_chat_banned: bool,
    /// 消息查询方向，默认 Desc。
    pub direction: QueryDirection,
    /// 分页偏移, 首次传空, 后续拉取采用上一次返回的 nextToken
    pub next_token: String,
    /// 分页拉取数量，默认 100。
    pub limit: u32,
}
impl Default for TeamMemberQueryOption {
    fn default() -> Self {
        Self {
            role_query_type: Default::default(),
            only_chat_banned: Default::default(),
            direction: Default::default(),
            next_token: Default::default(),
            limit: 100,
        }
    }
}
/// 指定用户在群内的角色、群昵称、入群时间和成员状态。
///
/// # 示例
///
/// ```
/// use nim::TeamMember;
/// let value = TeamMember::default();
/// assert!(value.team_id.is_empty());
/// assert_eq!(value.team_type, nim::TeamType::Normal);
/// ```
#[derive(Clone, Debug)]
pub struct TeamMember {
    /// 群组ID
    pub team_id: String,
    /// 群组类型，默认 Normal。
    pub team_type: TeamType,
    /// 群组成员账号
    pub account_id: String,
    /// 群组成员类型
    pub member_role: Option<TeamMemberRole>,
    /// 群组昵称
    pub team_nick: Option<String>,
    /// 服务端扩展字段
    pub server_extension: Option<String>,
    /// 入群时间
    pub join_time: Option<u64>,
    /// 更新时间
    pub update_time: Option<u64>,
    /// 入群邀请人
    pub invitor_account_id: Option<String>,
    /// 是否在群中，默认 false。
    pub in_team: bool,
    /// 聊天是否被禁言，默认 false。
    pub chat_banned: bool,
    /// 特别关注群成员 account ID 列表
    pub follow_account_ids: Vec<String>,
    /// 群成员属性位标志，包含群消息免打扰设置，供 SDK 内部使用。
    pub bits: Option<u64>,
}
impl Default for TeamMember {
    fn default() -> Self {
        Self {
            team_id: Default::default(),
            team_type: TeamType::Normal,
            account_id: Default::default(),
            member_role: Default::default(),
            team_nick: Default::default(),
            server_extension: Default::default(),
            join_time: Default::default(),
            update_time: Default::default(),
            invitor_account_id: Default::default(),
            in_team: Default::default(),
            chat_banned: Default::default(),
            follow_account_ids: Default::default(),
            bits: Default::default(),
        }
    }
}
/// 分页查询群成员的结果，包含成员列表和下一页标记。
///
/// # 示例
///
/// ```
/// use nim::TeamMemberListResult;
/// let value = TeamMemberListResult::default();
/// assert!(!value.finished);
/// assert!(value.next_token.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct TeamMemberListResult {
    /// 数据是否拉取完毕，默认 false。
    pub finished: bool,
    /// 下一次查询的偏移量
    pub next_token: String,
    /// 拉取的成员列表
    pub member_list: Vec<TeamMember>,
}
/// 按操作类型和处理状态分页查询群申请及邀请的条件。
///
/// # 示例
///
/// ```
/// use nim::TeamJoinActionInfoQueryOption;
/// let value = TeamJoinActionInfoQueryOption::default();
/// assert!(value.types.is_empty());
/// assert_eq!(value.offset, 0);
/// ```
#[derive(Clone, Debug)]
pub struct TeamJoinActionInfoQueryOption {
    /// 查询类型
    pub types: Vec<TeamJoinActionType>,
    /// 分页偏移
    pub offset: u64,
    /// 查询数量，默认 50。
    pub limit: u32,
    /// 查询状态
    pub status: Vec<TeamJoinActionStatus>,
}
impl Default for TeamJoinActionInfoQueryOption {
    fn default() -> Self {
        Self {
            types: Default::default(),
            offset: Default::default(),
            limit: 50,
            status: Default::default(),
        }
    }
}
/// 群申请及邀请分页结果，包含本页记录和下一页偏移量。
///
/// # 示例
///
/// ```
/// use nim::TeamJoinActionInfoResult;
/// let value = TeamJoinActionInfoResult::default();
/// assert!(value.infos.is_empty());
/// assert_eq!(value.offset, 0);
/// ```
#[derive(Clone, Debug, Default)]
pub struct TeamJoinActionInfoResult {
    /// 查询返回的列表
    pub infos: Vec<TeamJoinActionInfo>,
    /// 下一次的偏移量，默认 0。
    pub offset: u64,
    /// 分页结束，默认 false。
    pub finished: bool,
}
/// 群信息检索参数 SDK 10.9.50
///
/// # 示例
///
/// ```
/// use nim::TeamSearchParams;
/// let value = TeamSearchParams::default();
/// assert!(value.keyword_list.is_empty());
/// assert!(value.keyword_match_type.is_some());
/// ```
#[derive(Clone, Debug)]
pub struct TeamSearchParams {
    /// 要查询的关键字列表，最多支持 5 个
    pub keyword_list: Vec<String>,
    /// 指定关键字列表匹配类型，见 SearchKeywordMathType，默认为 SearchKeywordMathTypeOr
    pub keyword_match_type: Option<SearchKeywordMathType>,
    /// 匹配群类型，为空则匹配所有类型
    pub team_types: Option<Vec<TeamType>>,
    /// 搜索的数量限制，默认为 20，不建议超过 100，该参数仅云端检索有效
    pub limit: Option<u32>,
    /// 起始位置，首次传“”， 后续传上次返回的nextToken，该参数仅云端检索有效
    pub next_token: Option<String>,
}
impl Default for TeamSearchParams {
    fn default() -> Self {
        Self {
            keyword_list: Default::default(),
            keyword_match_type: Some(SearchKeywordMathType::Or),
            team_types: Default::default(),
            limit: Some(20),
            next_token: Default::default(),
        }
    }
}
/// 按关键字、群组和账号匹配规则搜索群成员的分页条件。
///
/// # 示例
///
/// ```
/// use nim::TeamMemberSearchOption;
/// let value = TeamMemberSearchOption::default();
/// assert!(value.keyword.is_empty());
/// assert_eq!(value.team_type, nim::TeamType::Normal);
/// ```
#[derive(Clone, Debug)]
pub struct TeamMemberSearchOption {
    /// 搜索关键词，不为空
    pub keyword: String,
    /// 群组类型，默认 Normal。
    pub team_type: TeamType,
    /// 群组ID，如果不传则检索所有群，如果需要检索特定的群，则需要同时传入 teamId + teamType
    pub team_id: Option<String>,
    /// 是否按账号 ID 查询 SDK 10.9.1，默认 false。
    pub search_account_id: bool,
    /// 起始位置，首次传空， 后续传上次返回的 nextToken
    pub next_token: String,
    /// 按照 joinTime 排序，默认时间降序排列
    pub order: SortOrder,
    /// 查询成员的个数，默认 10
    pub limit: u32,
}
impl Default for TeamMemberSearchOption {
    fn default() -> Self {
        Self {
            keyword: Default::default(),
            team_type: TeamType::Normal,
            team_id: Default::default(),
            search_account_id: Default::default(),
            next_token: Default::default(),
            order: Default::default(),
            limit: 10,
        }
    }
}
/// 群摘要 SDK 10.9.50
///
/// # 示例
///
/// ```
/// use nim::TeamRefer;
/// let value = TeamRefer::default();
/// assert!(value.team_id.is_empty());
/// assert_eq!(value.team_type, nim::TeamType::Normal);
/// ```
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct TeamRefer {
    /// 群组ID
    pub team_id: String,
    /// 群组类型，默认 Normal。
    pub team_type: TeamType,
}
impl Default for TeamRefer {
    fn default() -> Self {
        Self {
            team_id: Default::default(),
            team_type: TeamType::Normal,
        }
    }
}
/// 群成员检索参数 SDK 10.9.50
///
/// # 示例
///
/// ```
/// use nim::SearchTeamMemberParams;
/// let value = SearchTeamMemberParams::default();
/// assert!(value.keyword_list.is_empty());
/// assert!(value.keyword_match_type.is_some());
/// ```
#[derive(Clone, Debug)]
pub struct SearchTeamMemberParams {
    /// 要查询的关键字列表，最多支持 5 个
    pub keyword_list: Vec<String>,
    /// 指定关键字列表匹配类型，见 SearchKeywordMathType，默认为 SearchKeywordMathTypeOr
    pub keyword_match_type: Option<SearchKeywordMathType>,
    /// 需要检索的群ID列表，为空则匹配全部群成员，最大为 50
    pub team_refers: Option<Vec<TeamRefer>>,
    /// 是否搜索用户账号，默认 false
    pub search_account_id: bool,
    /// 是否同时搜索群昵称, 默认 true，searchAccountId 和 searchTeamNick 不能同时为 false， 否返回参数错误
    pub search_team_nick: bool,
    /// 搜索的数量限制，默认为 20，不建议超过 100，该参数仅云端检索有效
    pub limit: Option<u32>,
    /// 起始位置，首次传“”， 后续传上次返回的nextToken，该参数仅云端检索有效
    pub next_token: Option<String>,
}
impl Default for SearchTeamMemberParams {
    fn default() -> Self {
        Self {
            keyword_list: Default::default(),
            keyword_match_type: Some(SearchKeywordMathType::Or),
            team_refers: Default::default(),
            search_account_id: Default::default(),
            search_team_nick: true,
            limit: Some(20),
            next_token: Default::default(),
        }
    }
}
native_enum! {
    /// 群申请类型分类枚举 SDK 10.9.70
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::TeamJoinActionTeamType;
    /// let value = TeamJoinActionTeamType::Normal;
    /// assert_eq!(i32::from(value), 1);
    /// ```
    pub enum TeamJoinActionTeamType {
        /// 高级群
        #[default]
        Normal = 1,
        /// 超大群
        Super = 2,
        /// 所有群
        All = 3,
    }
}
/// 群申请清理选项 SDK 10.9.70
///
/// # 示例
///
/// ```
/// use nim::TeamClearJoinActionInfoOption;
/// let value = TeamClearJoinActionInfoOption::default();
/// assert!(value.timestamp.is_none());
/// assert!(value.r#type.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct TeamClearJoinActionInfoOption {
    /// 时间戳，默认当前时间戳，会删除这个时间之前的所有记录
    pub timestamp: Option<i64>,
    /// 要清理的申请群类型，默认所有类型的群
    pub r#type: Option<TeamJoinActionTeamType>,
}
/// 群组服务。客户端未初始化时返回 191001。异步请求在关闭时取消等待，丢弃 Future 不会撤销已提交的原生操作。
///
/// # 示例
///
/// ```no_run
/// fn get() -> nim::Result<nim::TeamService> {
///     nim::Client::team_service()
/// }
/// ```
#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct TeamService;
