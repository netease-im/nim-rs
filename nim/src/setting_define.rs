native_enum! {
    /// 群消息免打扰模式，指定哪些群消息需要静音。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::TeamMessageMuteMode;
    /// let value = TeamMessageMuteMode::Off;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum TeamMessageMuteMode {
        /// 群消息免打扰关闭
        #[default]
        Off = 0,
        /// 群消息免打扰开启
        On = 1,
        /// 群主/管理员消息免打扰关闭
        NormalOn = 2,
    }
}
native_enum! {
    /// 单聊消息免打扰模式。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::P2PMessageMuteMode;
    /// let value = P2PMessageMuteMode::Off;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum P2PMessageMuteMode {
        /// 点对点消息免打扰关闭
        #[default]
        Off = 0,
        /// 点对点消息免打扰开启
        On = 1,
    }
}
/// 消息免打扰时段及推送详情显示设置。
///
/// # 示例
///
/// ```
/// use nim::DndConfig;
/// let value = DndConfig::default();
/// assert!(!value.show_detail);
/// assert!(!value.dnd_on);
/// ```
#[derive(Clone, Debug, Default)]
pub struct DndConfig {
    /// 是否显示详情，默认 false。
    pub show_detail: bool,
    /// 免打扰是否开启，默认 false。
    pub dnd_on: bool,
    /// 如果开启免打扰，开始小时数 (Integer)，默认 0。
    pub from_h: u32,
    /// 如果开启免打扰，开始分钟数 (Integer)，默认 0。
    pub from_m: u32,
    /// 如果开启免打扰，截止小时数 (Integer)，默认 0。
    pub to_h: u32,
    /// 如果开启免打扰，截止分钟数 (Integer)，默认 0。
    pub to_m: u32,
}
/// 设置服务。客户端未初始化时返回 191001。异步请求在关闭时取消等待，丢弃 Future 不会撤销已提交的原生操作。
///
/// # 示例
///
/// ```no_run
/// fn get() -> nim::Result<nim::SettingService> {
///     nim::Client::setting_service()
/// }
/// ```
#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct SettingService;
