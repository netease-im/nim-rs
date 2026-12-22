/// 更新本人用户资料时提交的昵称、头像、联系方式等字段。
///
/// # 示例
///
/// ```
/// use nim::UserUpdateParams;
/// let value = UserUpdateParams::default();
/// assert!(value.name.is_none());
/// assert!(value.avatar.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct UserUpdateParams {
    /// 用户昵称
    pub name: Option<String>,
    /// 用户头像
    pub avatar: Option<String>,
    /// 用户签名
    pub sign: Option<String>,
    /// 用户邮箱
    pub email: Option<String>,
    /// 用户生日
    pub birthday: Option<String>,
    /// 用户手机号
    pub mobile: Option<String>,
    /// 用户性别
    pub gender: Option<u32>,
    /// 用户扩展字段
    pub server_extension: Option<String>,
}
/// 用户搜索选项
///
/// # 示例
///
/// ```
/// use nim::UserSearchOption;
/// let value = UserSearchOption::default();
/// assert!(value.keyword.is_empty());
/// assert!(value.search_name);
/// ```
#[derive(Clone, Debug)]
pub struct UserSearchOption {
    /// 搜索关键字
    pub keyword: String,
    /// 是否搜索用户昵称，默认 true。
    pub search_name: bool,
    /// 是否搜索用户账号，默认 false。
    pub search_account_id: bool,
    /// 是否搜索手机号，默认 false。
    pub search_mobile: bool,
}
impl Default for UserSearchOption {
    fn default() -> Self {
        Self {
            keyword: Default::default(),
            search_name: true,
            search_account_id: Default::default(),
            search_mobile: Default::default(),
        }
    }
}
/// 用户资料服务。客户端未初始化时返回 191001。异步请求在关闭时取消等待，丢弃 Future 不会撤销已提交的原生操作。
///
/// # 示例
///
/// ```no_run
/// fn get() -> nim::Result<nim::UserService> {
///     nim::Client::user_service()
/// }
/// ```
#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct UserService;
