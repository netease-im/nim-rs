use crate::*;
native_enum! {
    /// 添加好友的方式，区分直接添加和发送申请。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::FriendAddMode;
    /// let value = FriendAddMode::Add;
    /// assert_eq!(i32::from(value), 1);
    /// ```
    pub enum FriendAddMode {
        /// 直接添加对方为好友
        #[default]
        Add = 1,
        /// 请求添加对方为好友, 对方需要验证
        Apply = 2,
    }
}
/// 添加好友时选择的添加方式和申请附言。
///
/// # 示例
///
/// ```
/// use nim::FriendAddParams;
/// let value = FriendAddParams::default();
/// assert_eq!(value.add_mode, nim::FriendAddMode::Add);
/// assert!(value.postscript.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct FriendAddParams {
    /// 添加好友模式，默认 Add。
    pub add_mode: FriendAddMode,
    /// 添加/申请添加好友的附言
    pub postscript: Option<String>,
}
/// 删除好友时是否一并删除备注的设置。
///
/// # 示例
///
/// ```
/// use nim::FriendDeleteParams;
/// let value = FriendDeleteParams::default();
/// assert!(!value.delete_alias);
/// ```
#[derive(Clone, Debug, Default)]
pub struct FriendDeleteParams {
    /// 是否删除备注，默认 false。
    pub delete_alias: bool,
}
native_enum! {
    /// 好友申请的当前处理状态。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::FriendAddApplicationStatus;
    /// let value = FriendAddApplicationStatus::Init;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum FriendAddApplicationStatus {
        /// 未处理
        #[default]
        Init = 0,
        /// 已同意
        Agreed = 1,
        /// 已拒绝
        Rejected = 2,
        /// 已过期
        Expired = 3,
        /// 直接加为好友 SDK 10.3.0
        DirectAdd = 4,
    }
}
/// 好友申请记录，包含申请双方、附言和处理状态。
///
/// # 示例
///
/// ```
/// use nim::FriendAddApplication;
/// let value = FriendAddApplication::default();
/// assert!(value.server_id.is_empty());
/// assert!(value.applicant_account_id.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct FriendAddApplication {
    /// 申请记录 ID SDK 10.9.60
    pub server_id: String,
    /// 申请者账号
    pub applicant_account_id: String,
    /// 被申请者账号
    pub recipient_account_id: String,
    /// 操作者账号
    pub operator_account_id: String,
    /// 最新附言
    pub postscript: Option<String>,
    /// 状态，默认 Init。
    pub status: FriendAddApplicationStatus,
    /// 时间，默认 0。
    pub timestamp: u64,
    /// 更新时间 SDK 10.9.60，默认 0。
    pub update_timestamp: u64,
    /// 是否已读，默认 false。
    pub read: bool,
    /// 附言历史 SDK 10.9.60
    pub postscript_history: Vec<Postscript>,
}
/// 更新好友备注和服务端扩展信息的参数。
///
/// # 示例
///
/// ```
/// use nim::FriendSetParams;
/// let value = FriendSetParams::default();
/// assert!(value.alias.is_none());
/// assert!(value.server_extension.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct FriendSetParams {
    /// 别名
    pub alias: Option<String>,
    /// 扩展字段
    pub server_extension: Option<String>,
}
/// 好友关系资料，包括备注、扩展信息和对应的用户资料。
///
/// # 示例
///
/// ```
/// use nim::Friend;
/// let value = Friend::default();
/// assert!(value.account_id.is_empty());
/// assert!(value.alias.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct Friend {
    /// 好友账号
    pub account_id: String,
    /// 好友备注
    pub alias: Option<String>,
    /// 好友扩展字段
    pub server_extension: Option<String>,
    /// 用户扩展字段
    pub customer_extension: Option<String>,
    /// 创建时间
    pub create_time: Option<u64>,
    /// 更新时间
    pub update_time: Option<u64>,
    /// 好友对应的用户信息
    pub user_profile: User,
    /// 本人与对方的正向好友关系标志，供 SDK 内部使用。
    pub flag: Option<u32>,
    /// 对方与本人的反向好友关系标志，供 SDK 内部使用。
    pub beflag: Option<u32>,
}
/// 按处理状态分页查询好友申请的条件。
///
/// # 示例
///
/// ```
/// use nim::FriendAddApplicationQueryOption;
/// let value = FriendAddApplicationQueryOption::default();
/// assert_eq!(value.offset, 0);
/// assert_eq!(value.limit, 50);
/// ```
#[derive(Clone, Debug)]
pub struct FriendAddApplicationQueryOption {
    /// 分页偏移
    pub offset: u64,
    /// 查询数量，默认 50。
    pub limit: u32,
    /// 查询状态
    pub status: Vec<FriendAddApplicationStatus>,
}
impl Default for FriendAddApplicationQueryOption {
    fn default() -> Self {
        Self {
            offset: Default::default(),
            limit: 50,
            status: Default::default(),
        }
    }
}
/// 好友申请分页结果，包含本页记录及后续查询偏移量。
///
/// # 示例
///
/// ```
/// use nim::FriendAddApplicationResult;
/// let value = FriendAddApplicationResult::default();
/// assert!(value.infos.is_empty());
/// assert_eq!(value.offset, 0);
/// ```
#[derive(Clone, Debug, Default)]
pub struct FriendAddApplicationResult {
    /// 查询返回的列表
    pub infos: Vec<FriendAddApplication>,
    /// 下一次的偏移量，默认 0。
    pub offset: u64,
    /// 分页结束，默认 false。
    pub finished: bool,
}
/// 搜索好友的关键字和匹配字段。
///
/// # 示例
///
/// ```
/// use nim::FriendSearchOption;
/// let value = FriendSearchOption::default();
/// assert!(value.keyword.is_empty());
/// assert!(value.search_alias);
/// ```
#[derive(Clone, Debug)]
pub struct FriendSearchOption {
    /// 搜索关键字， 默认搜索好友备注， 可以指定是否同时搜索用户账号
    pub keyword: String,
    /// 是否搜索用户昵称，默认 true。
    pub search_alias: bool,
    /// 是否搜索用户账号，默认 false。
    pub search_account_id: bool,
}
impl Default for FriendSearchOption {
    fn default() -> Self {
        Self {
            keyword: Default::default(),
            search_alias: true,
            search_account_id: Default::default(),
        }
    }
}
native_enum! {
    /// 好友申请查询类型 SDK 10.9.60
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::FriendAddApplicationType;
    /// let value = FriendAddApplicationType::FromSelf;
    /// assert_eq!(i32::from(value), 1);
    /// ```
    pub enum FriendAddApplicationType {
        /// 我发起的好友申请
        #[default]
        FromSelf = 1,
        /// 我收到的好友申请
        ToSelf = 2,
        /// 所有好友申请
        All = 3,
    }
}
/// 清除好友申请选项 SDK 10.9.60
///
/// # 示例
///
/// ```
/// use nim::FriendClearAddApplicationOption;
/// let value = FriendClearAddApplicationOption::default();
/// assert_eq!(value.timestamp, 0);
/// assert_eq!(value.r#type, nim::FriendAddApplicationType::All);
/// ```
#[derive(Clone, Debug)]
pub struct FriendClearAddApplicationOption {
    /// 时间戳，默认当前时间戳，会删除这个时间之前的所有记录
    pub timestamp: i64,
    /// 好友申请类型，默认全部
    pub r#type: FriendAddApplicationType,
}
impl Default for FriendClearAddApplicationOption {
    fn default() -> Self {
        Self {
            timestamp: Default::default(),
            r#type: FriendAddApplicationType::All,
        }
    }
}
native_enum! {
    /// 删除好友关系的发起方，区分本人和对方。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::FriendDeletionType;
    /// let value = FriendDeletionType::BySelf;
    /// assert_eq!(i32::from(value), 1);
    /// ```
    pub enum FriendDeletionType {
        /// 自己删除好友
        #[default]
        BySelf = 1,
        /// 对方删除好友
        ByPeer = 2,
    }
}
/// 好友服务。客户端未初始化时返回 191001。异步请求在关闭时取消等待，丢弃 Future 不会撤销已提交的原生操作。
///
/// # 示例
///
/// ```no_run
/// fn get() -> nim::Result<nim::FriendService> {
///     nim::Client::friend_service()
/// }
/// ```
#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct FriendService;
