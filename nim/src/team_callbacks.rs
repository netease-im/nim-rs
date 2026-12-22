use crate::*;
type TeamOnSyncStartedHandler = Box<dyn Fn() + Send + Sync>;
type TeamOnSyncFinishedHandler = Box<dyn Fn() + Send + Sync>;
type TeamOnTeamLeftHandler = Box<dyn Fn(&Team, bool) + Send + Sync>;
type TeamOnTeamMemberJoinedHandler = Box<dyn Fn(&[TeamMember]) + Send + Sync>;
type TeamOnTeamMemberKickedHandler = Box<dyn Fn(&str, &[TeamMember]) + Send + Sync>;
type TeamOnTeamMemberLeftHandler = Box<dyn Fn(&[TeamMember]) + Send + Sync>;
type TeamOnTeamMemberInfoUpdatedHandler = Box<dyn Fn(&[TeamMember]) + Send + Sync>;
/// 服务事件。数据由事件持有，可在接收后跨线程使用。
///
/// ```
/// use nim::TeamEvent;
/// fn matches_event(event: &TeamEvent) -> bool {
///     matches!(event, TeamEvent::SyncStarted)
/// }
/// ```
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum TeamEvent {
    /// 群组信息同步开始
    SyncStarted,
    /// 群组信息同步完成
    SyncFinished,
    /// 群组信息同步失败
    SyncFailed(Error),
    /// 群组创建
    TeamCreated(Team),
    /// 群组解散
    TeamDismissed(Team),
    /// 加入群组
    TeamJoined(Team),
    /// 离开群组
    TeamLeft(Team, bool),
    /// 群组信息更新
    TeamInfoUpdated(Team),
    /// 群组成员加入
    TeamMemberJoined(Vec<TeamMember>),
    /// 群组成员被踢
    TeamMemberKicked(String, Vec<TeamMember>),
    /// 群组成员退出群组
    TeamMemberLeft(Vec<TeamMember>),
    /// 群组成员信息变更
    TeamMemberInfoUpdated(Vec<TeamMember>),
    /// 收到入群信息
    ReceiveTeamJoinActionInfo(TeamJoinActionInfo),
}

#[derive(Default)]
pub(crate) struct TeamListener {
    pub(crate) on_sync_started: Option<TeamOnSyncStartedHandler>,
    pub(crate) on_sync_finished: Option<TeamOnSyncFinishedHandler>,
    pub(crate) on_sync_failed: Option<RefHandler<Error>>,
    pub(crate) on_team_created: Option<RefHandler<Team>>,
    pub(crate) on_team_dismissed: Option<RefHandler<Team>>,
    pub(crate) on_team_joined: Option<RefHandler<Team>>,
    pub(crate) on_team_left: Option<TeamOnTeamLeftHandler>,
    pub(crate) on_team_info_updated: Option<RefHandler<Team>>,
    pub(crate) on_team_member_joined: Option<TeamOnTeamMemberJoinedHandler>,
    pub(crate) on_team_member_kicked: Option<TeamOnTeamMemberKickedHandler>,
    pub(crate) on_team_member_left: Option<TeamOnTeamMemberLeftHandler>,
    pub(crate) on_team_member_info_updated: Option<TeamOnTeamMemberInfoUpdatedHandler>,
    pub(crate) on_receive_team_join_action_info: Option<RefHandler<TeamJoinActionInfo>>,
}

impl TeamListener {
    pub(crate) fn events(tx: crate::event_stream::EventSender<TeamEvent>) -> Self {
        Self {
            on_sync_started: forward!(tx, || TeamEvent::SyncStarted),
            on_sync_finished: forward!(tx, || TeamEvent::SyncFinished),
            on_sync_failed: forward!(tx, |value| TeamEvent::SyncFailed(value.clone())),
            on_team_created: forward!(tx, |value| TeamEvent::TeamCreated(value.clone())),
            on_team_dismissed: forward!(tx, |value| TeamEvent::TeamDismissed(value.clone())),
            on_team_joined: forward!(tx, |value| TeamEvent::TeamJoined(value.clone())),
            on_team_left: forward!(tx, |value, detail| TeamEvent::TeamLeft(
                value.clone(),
                detail
            )),
            on_team_info_updated: forward!(tx, |value| TeamEvent::TeamInfoUpdated(value.clone())),
            on_team_member_joined: forward!(tx, |value| TeamEvent::TeamMemberJoined(
                value.to_vec()
            )),
            on_team_member_kicked: forward!(tx, |value, detail| TeamEvent::TeamMemberKicked(
                value.to_owned(),
                detail.to_vec()
            )),
            on_team_member_left: forward!(tx, |value| TeamEvent::TeamMemberLeft(value.to_vec())),
            on_team_member_info_updated: forward!(tx, |value| TeamEvent::TeamMemberInfoUpdated(
                value.to_vec()
            )),
            on_receive_team_join_action_info: forward!(tx, |value| {
                TeamEvent::ReceiveTeamJoinActionInfo(value.clone())
            }),
        }
    }
}
