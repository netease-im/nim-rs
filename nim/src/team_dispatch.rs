use crate::team_service::LISTENERS;
use crate::*;
use listener::dispatch;

pub(crate) fn team_listener(user_data: *mut c_void) -> sys::TeamListener {
    sys::TeamListener {
        has_listener: Some(has_listener),
        on_sync_started: Some(on_sync_started),
        on_sync_finished: Some(on_sync_finished),
        on_sync_failed: Some(on_sync_failed),
        on_team_created: Some(on_team_created),
        on_team_dismissed: Some(on_team_dismissed),
        on_team_joined: Some(on_team_joined),
        on_team_left: Some(on_team_left),
        on_team_info_updated: Some(on_team_info_updated),
        on_team_member_joined: Some(on_team_member_joined),
        on_team_member_kicked: Some(on_team_member_kicked),
        on_team_member_left: Some(on_team_member_left),
        on_team_member_info_updated: Some(on_team_member_info_updated),
        on_receive_team_join_action_info: Some(on_receive_team_join_action_info),
        release: Some(listener::release_registration_id),
        user_data,
    }
}

unsafe extern "C" fn has_listener(event: i32, user_data: *mut c_void) -> u8 {
    let registration_id = *user_data.cast::<u64>();
    use sys::team_event::*;
    listener::interested(&LISTENERS, registration_id, |l| match event {
        SYNC_STARTED => l.on_sync_started.is_some(),
        SYNC_FINISHED => l.on_sync_finished.is_some(),
        SYNC_FAILED => l.on_sync_failed.is_some(),
        TEAM_CREATED => l.on_team_created.is_some(),
        TEAM_DISMISSED => l.on_team_dismissed.is_some(),
        TEAM_JOINED => l.on_team_joined.is_some(),
        TEAM_LEFT => l.on_team_left.is_some(),
        TEAM_INFO_UPDATED => l.on_team_info_updated.is_some(),
        TEAM_MEMBER_JOINED => l.on_team_member_joined.is_some(),
        TEAM_MEMBER_KICKED => l.on_team_member_kicked.is_some(),
        TEAM_MEMBER_LEFT => l.on_team_member_left.is_some(),
        TEAM_MEMBER_INFO_UPDATED => l.on_team_member_info_updated.is_some(),
        RECEIVE_TEAM_JOIN_ACTION_INFO => l.on_receive_team_join_action_info.is_some(),
        _ => false,
    }) as u8
}

unsafe extern "C" fn on_sync_started(user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_sync_started {
            f();
        }
    });
}
unsafe extern "C" fn on_sync_finished(user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_sync_finished {
            f();
        }
    });
}
unsafe extern "C" fn on_sync_failed(error: sys::Error, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    let error: Error = error_from(&error);
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_sync_failed {
            f(&error);
        }
    });
}
unsafe extern "C" fn on_team_created(team: sys::Team, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    let team: Team = Team::from_raw(&team);
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_team_created {
            f(&team);
        }
    });
}
unsafe extern "C" fn on_team_dismissed(team: sys::Team, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    let team: Team = Team::from_raw(&team);
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_team_dismissed {
            f(&team);
        }
    });
}
unsafe extern "C" fn on_team_joined(team: sys::Team, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    let team: Team = Team::from_raw(&team);
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_team_joined {
            f(&team);
        }
    });
}
unsafe extern "C" fn on_team_left(team: sys::Team, is_kicked: u8, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    let team: Team = Team::from_raw(&team);
    let is_kicked: bool = is_kicked != 0;
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_team_left {
            f(&team, is_kicked);
        }
    });
}
unsafe extern "C" fn on_team_info_updated(team: sys::Team, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    let team: Team = Team::from_raw(&team);
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_team_info_updated {
            f(&team);
        }
    });
}
unsafe extern "C" fn on_team_member_joined(
    team_members: sys::TeamMemberList,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let team_members: Vec<TeamMember> = slice(team_members.data, team_members.len)
        .iter()
        .map(|v| TeamMember::from_raw(v))
        .collect();
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_team_member_joined {
            f(&team_members);
        }
    });
}
unsafe extern "C" fn on_team_member_kicked(
    operate_account_id: sys::StringView,
    team_members: sys::TeamMemberList,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let operate_account_id: String = text(operate_account_id);
    let team_members: Vec<TeamMember> = slice(team_members.data, team_members.len)
        .iter()
        .map(|v| TeamMember::from_raw(v))
        .collect();
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_team_member_kicked {
            f(&operate_account_id, &team_members);
        }
    });
}
unsafe extern "C" fn on_team_member_left(
    team_members: sys::TeamMemberList,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let team_members: Vec<TeamMember> = slice(team_members.data, team_members.len)
        .iter()
        .map(|v| TeamMember::from_raw(v))
        .collect();
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_team_member_left {
            f(&team_members);
        }
    });
}
unsafe extern "C" fn on_team_member_info_updated(
    team_members: sys::TeamMemberList,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let team_members: Vec<TeamMember> = slice(team_members.data, team_members.len)
        .iter()
        .map(|v| TeamMember::from_raw(v))
        .collect();
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_team_member_info_updated {
            f(&team_members);
        }
    });
}
unsafe extern "C" fn on_receive_team_join_action_info(
    join_action_info: sys::TeamJoinActionInfo,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let join_action_info: TeamJoinActionInfo = TeamJoinActionInfo::from_raw(&join_action_info);
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_receive_team_join_action_info {
            f(&join_action_info);
        }
    });
}
pub(crate) unsafe extern "C" fn receive_create_team_result(
    value: *const sys::CreateTeamResult,
    user_data: *mut c_void,
) {
    request::result(user_data, value.as_ref(), |value| -> CreateTeamResult {
        CreateTeamResult::from_raw(value)
    });
}
pub(crate) unsafe extern "C" fn receive_team(value: *const sys::Team, user_data: *mut c_void) {
    request::result(user_data, value.as_ref(), |value| -> Team {
        Team::from_raw(value)
    });
}
pub(crate) unsafe extern "C" fn receive_team_list(
    value: *const sys::TeamList,
    user_data: *mut c_void,
) {
    request::result(user_data, value.as_ref(), |value| -> Vec<Team> {
        slice(value.data, value.len)
            .iter()
            .map(|v| Team::from_raw(v))
            .collect()
    });
}
pub(crate) unsafe extern "C" fn receive_team_member_list_result(
    value: *const sys::TeamMemberListResult,
    user_data: *mut c_void,
) {
    request::result(user_data, value.as_ref(), |value| -> TeamMemberListResult {
        TeamMemberListResult::from_raw(value)
    });
}
pub(crate) unsafe extern "C" fn receive_team_member_list(
    value: *const sys::TeamMemberList,
    user_data: *mut c_void,
) {
    request::result(user_data, value.as_ref(), |value| -> Vec<TeamMember> {
        slice(value.data, value.len)
            .iter()
            .map(|v| TeamMember::from_raw(v))
            .collect()
    });
}
pub(crate) unsafe extern "C" fn receive_string_map(
    value: *const sys::StringMap,
    user_data: *mut c_void,
) {
    request::result(
        user_data,
        value.as_ref(),
        |value| -> BTreeMap<String, String> {
            slice(value.data, value.len)
                .iter()
                .map(|v| (text(v.key), text(v.value)))
                .collect()
        },
    );
}
pub(crate) unsafe extern "C" fn receive_team_join_action_info_result(
    value: *const sys::TeamJoinActionInfoResult,
    user_data: *mut c_void,
) {
    request::result(
        user_data,
        value.as_ref(),
        |value| -> TeamJoinActionInfoResult { TeamJoinActionInfoResult::from_raw(value) },
    );
}
pub(crate) unsafe extern "C" fn receive_team_refer_team_member_list_map(
    value: *const sys::TeamReferTeamMemberListMap,
    user_data: *mut c_void,
) {
    request::result(
        user_data,
        value.as_ref(),
        |value| -> BTreeMap<TeamRefer, Vec<TeamMember>> {
            slice(value.data, value.len)
                .iter()
                .map(|v| {
                    (
                        TeamRefer::from_raw(&v.key),
                        slice(v.value.data, v.value.len)
                            .iter()
                            .map(|v| TeamMember::from_raw(v))
                            .collect(),
                    )
                })
                .collect()
        },
    );
}
