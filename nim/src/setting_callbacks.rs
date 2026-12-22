use crate::*;
type SettingOnTeamMessageMuteModeChangedHandler =
    Box<dyn Fn(&str, TeamType, TeamMessageMuteMode) + Send + Sync>;
type SettingOnP2PMessageMuteModeChangedHandler =
    Box<dyn Fn(&str, P2PMessageMuteMode) + Send + Sync>;
type SettingOnPushMobileOnDesktopOnlineHandler = Box<dyn Fn(bool) + Send + Sync>;
/// 服务事件。数据由事件持有，可在接收后跨线程使用。
///
/// ```
/// use nim::SettingEvent;
/// fn matches_event(event: &SettingEvent) -> bool {
///     matches!(event, SettingEvent::TeamMessageMuteModeChanged(..))
/// }
/// ```
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum SettingEvent {
    /// 群组消息免打扰
    TeamMessageMuteModeChanged(String, TeamType, TeamMessageMuteMode),
    /// 点对点消息免打扰
    P2PMessageMuteModeChanged(String, P2PMessageMuteMode),
    /// 当桌面端在线时，移动端是否需要推送配置
    PushMobileOnDesktopOnline(bool),
}

#[derive(Default)]
pub(crate) struct SettingListener {
    pub(crate) on_team_message_mute_mode_changed:
        Option<SettingOnTeamMessageMuteModeChangedHandler>,
    pub(crate) on_p2p_message_mute_mode_changed: Option<SettingOnP2PMessageMuteModeChangedHandler>,
    pub(crate) on_push_mobile_on_desktop_online: Option<SettingOnPushMobileOnDesktopOnlineHandler>,
}

impl SettingListener {
    pub(crate) fn events(tx: crate::event_stream::EventSender<SettingEvent>) -> Self {
        Self {
            on_team_message_mute_mode_changed: forward!(tx, |value, detail, error| {
                SettingEvent::TeamMessageMuteModeChanged(value.to_owned(), detail, error)
            }),
            on_p2p_message_mute_mode_changed: forward!(tx, |value, detail| {
                SettingEvent::P2PMessageMuteModeChanged(value.to_owned(), detail)
            }),
            on_push_mobile_on_desktop_online: forward!(tx, |value| {
                SettingEvent::PushMobileOnDesktopOnline(value)
            }),
        }
    }
}
