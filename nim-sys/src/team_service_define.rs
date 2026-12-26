use crate::*;

pub mod team_event {
    pub const SYNC_STARTED: i32 = 1;
    pub const SYNC_FINISHED: i32 = 2;
    pub const SYNC_FAILED: i32 = 3;
    pub const TEAM_CREATED: i32 = 4;
    pub const TEAM_DISMISSED: i32 = 5;
    pub const TEAM_JOINED: i32 = 6;
    pub const TEAM_LEFT: i32 = 7;
    pub const TEAM_INFO_UPDATED: i32 = 8;
    pub const TEAM_MEMBER_JOINED: i32 = 9;
    pub const TEAM_MEMBER_KICKED: i32 = 10;
    pub const TEAM_MEMBER_LEFT: i32 = 11;
    pub const TEAM_MEMBER_INFO_UPDATED: i32 = 12;
    pub const RECEIVE_TEAM_JOIN_ACTION_INFO: i32 = 13;
}

#[repr(C)]
pub struct CreateTeamParams {
    pub name: StringView,
    pub team_type: i32,
    pub member_limit: *const u32,
    pub intro: StringView,
    pub announcement: StringView,
    pub avatar: StringView,
    pub server_extension: StringView,
    pub join_mode: i32,
    pub agree_mode: i32,
    pub invite_mode: i32,
    pub update_info_mode: i32,
    pub update_extension_mode: i32,
    pub chat_banned_mode: i32,
}
#[repr(C)]
pub struct Team {
    pub team_id: StringView,
    pub team_type: i32,
    pub name: StringView,
    pub owner_account_id: StringView,
    pub member_limit: u32,
    pub member_count: u32,
    pub create_time: u64,
    pub update_time: u64,
    pub intro: StringView,
    pub announcement: StringView,
    pub avatar: StringView,
    pub server_extension: StringView,
    pub customer_extension: StringView,
    pub join_mode: i32,
    pub agree_mode: i32,
    pub invite_mode: i32,
    pub update_info_mode: i32,
    pub update_extension_mode: i32,
    pub chat_banned_mode: i32,
    pub is_valid_team: u8,
    pub is_team_effective: u8,
    pub is_discussion: u8,
    pub bits: u32,
    pub team_member_time: *const u64,
}
#[repr(C)]
pub struct CreateTeamResult {
    pub team: Team,
    pub failed_list: StringList,
}
#[repr(C)]
pub struct UpdateTeamInfoParams {
    pub name: StringView,
    pub member_limit: *const u32,
    pub intro: StringView,
    pub announcement: StringView,
    pub avatar: StringView,
    pub server_extension: StringView,
    pub join_mode: *const i32,
    pub agree_mode: *const i32,
    pub invite_mode: *const i32,
    pub update_info_mode: *const i32,
    pub update_extension_mode: *const i32,
}
#[repr(C)]
pub struct TeamList {
    pub data: *const Team,
    pub len: usize,
}
#[repr(C)]
pub struct TeamInviteParams {
    pub invitee_account_ids: StringList,
    pub postscript: StringView,
    pub server_extension: StringView,
}
/// Both UTF-8 views are borrowed until the native call returns.
#[repr(C)]
pub struct TeamJoinActionParams {
    pub postscript: StringView,
    pub server_extension: StringView,
}
#[repr(C)]
pub struct TeamJoinActionInfo {
    pub action_type: i32,
    pub team_id: StringView,
    pub team_type: i32,
    pub operator_account_id: StringView,
    pub postscript: StringView,
    pub timestamp: u64,
    pub action_status: i32,
    pub server_extension: StringView,
    pub read: u8,
    pub from_account_id: StringView,
    pub target_account_id: StringView,
    pub server_id: StringView,
    pub update_timestamp: u64,
    pub postscript_history: PostscriptList,
}
#[repr(C)]
pub struct UpdateSelfMemberInfoParams {
    pub team_nick: StringView,
    pub server_extension: StringView,
    pub antispam_config: *const AntispamConfig,
}
#[repr(C)]
pub struct UpdateMemberNickParams {
    pub account_id: StringView,
    pub team_nick: StringView,
    pub antispam_config: *const AntispamConfig,
}
#[repr(C)]
pub struct TeamTypeList {
    pub data: *const i32,
    pub len: usize,
}
#[repr(C)]
pub struct TeamMemberQueryOption {
    pub role_query_type: i32,
    pub only_chat_banned: u8,
    pub direction: i32,
    pub next_token: StringView,
    pub limit: u32,
}
#[repr(C)]
pub struct TeamMember {
    pub team_id: StringView,
    pub team_type: i32,
    pub account_id: StringView,
    pub member_role: *const i32,
    pub team_nick: StringView,
    pub server_extension: StringView,
    pub join_time: *const u64,
    pub update_time: *const u64,
    pub invitor_account_id: StringView,
    pub in_team: u8,
    pub chat_banned: u8,
    pub follow_account_ids: StringList,
    pub bits: *const u64,
}
#[repr(C)]
pub struct TeamMemberList {
    pub data: *const TeamMember,
    pub len: usize,
}
#[repr(C)]
pub struct TeamMemberListResult {
    pub finished: u8,
    pub next_token: StringView,
    pub member_list: TeamMemberList,
}
#[repr(C)]
pub struct TeamJoinActionTypeList {
    pub data: *const i32,
    pub len: usize,
}
#[repr(C)]
pub struct TeamJoinActionStatusList {
    pub data: *const i32,
    pub len: usize,
}
#[repr(C)]
pub struct TeamJoinActionInfoQueryOption {
    pub types: TeamJoinActionTypeList,
    pub offset: u64,
    pub limit: u32,
    pub status: TeamJoinActionStatusList,
}
#[repr(C)]
pub struct TeamJoinActionInfoList {
    pub data: *const TeamJoinActionInfo,
    pub len: usize,
}
#[repr(C)]
pub struct TeamJoinActionInfoResult {
    pub infos: TeamJoinActionInfoList,
    pub offset: u64,
    pub finished: u8,
}
#[repr(C)]
pub struct TeamSearchParams {
    pub keyword_list: StringList,
    pub keyword_match_type: *const i32,
    pub team_types: *const TeamTypeList,
    pub limit: *const u32,
    pub next_token: StringView,
}
#[repr(C)]
pub struct TeamMemberSearchOption {
    pub keyword: StringView,
    pub team_type: i32,
    pub team_id: StringView,
    pub search_account_id: u8,
    pub next_token: StringView,
    pub order: i32,
    pub limit: u32,
}
#[repr(C)]
pub struct TeamRefer {
    pub team_id: StringView,
    pub team_type: i32,
}
#[repr(C)]
pub struct TeamReferList {
    pub data: *const TeamRefer,
    pub len: usize,
}
#[repr(C)]
pub struct SearchTeamMemberParams {
    pub keyword_list: StringList,
    pub keyword_match_type: *const i32,
    pub team_refers: *const TeamReferList,
    pub search_account_id: u8,
    pub search_team_nick: u8,
    pub limit: *const u32,
    pub next_token: StringView,
}
#[repr(C)]
pub struct TeamReferTeamMemberListMapPair {
    pub key: TeamRefer,
    pub value: TeamMemberList,
}
#[repr(C)]
pub struct TeamReferTeamMemberListMap {
    pub data: *const TeamReferTeamMemberListMapPair,
    pub len: usize,
}
#[repr(C)]
pub struct TeamClearJoinActionInfoOption {
    pub timestamp: *const i64,
    pub r#type: *const i32,
}

#[repr(C)]
pub struct TeamListenerHandle {
    _private: [u8; 0],
}

#[repr(C)]
pub struct TeamListener {
    pub has_listener: Option<unsafe extern "C" fn(i32, *mut std::ffi::c_void) -> u8>,
    pub on_sync_started: Option<unsafe extern "C" fn(*mut std::ffi::c_void)>,
    pub on_sync_finished: Option<unsafe extern "C" fn(*mut std::ffi::c_void)>,
    pub on_sync_failed: Option<unsafe extern "C" fn(crate::Error, *mut std::ffi::c_void)>,
    pub on_team_created: Option<unsafe extern "C" fn(crate::Team, *mut std::ffi::c_void)>,
    pub on_team_dismissed: Option<unsafe extern "C" fn(crate::Team, *mut std::ffi::c_void)>,
    pub on_team_joined: Option<unsafe extern "C" fn(crate::Team, *mut std::ffi::c_void)>,
    pub on_team_left: Option<unsafe extern "C" fn(crate::Team, u8, *mut std::ffi::c_void)>,
    pub on_team_info_updated: Option<unsafe extern "C" fn(crate::Team, *mut std::ffi::c_void)>,
    pub on_team_member_joined:
        Option<unsafe extern "C" fn(crate::TeamMemberList, *mut std::ffi::c_void)>,
    pub on_team_member_kicked: Option<
        unsafe extern "C" fn(crate::StringView, crate::TeamMemberList, *mut std::ffi::c_void),
    >,
    pub on_team_member_left:
        Option<unsafe extern "C" fn(crate::TeamMemberList, *mut std::ffi::c_void)>,
    pub on_team_member_info_updated:
        Option<unsafe extern "C" fn(crate::TeamMemberList, *mut std::ffi::c_void)>,
    pub on_receive_team_join_action_info:
        Option<unsafe extern "C" fn(crate::TeamJoinActionInfo, *mut std::ffi::c_void)>,
    pub release: Option<unsafe extern "C" fn(*mut std::ffi::c_void)>,
    pub user_data: *mut std::ffi::c_void,
}

#[test]
fn join_action_params_match_two_consecutive_string_views() {
    use std::mem::{align_of, offset_of, size_of};
    assert_eq!(align_of::<TeamJoinActionParams>(), align_of::<StringView>());
    assert_eq!(
        size_of::<TeamJoinActionParams>(),
        2 * size_of::<StringView>()
    );
    assert_eq!(offset_of!(TeamJoinActionParams, postscript), 0);
    assert_eq!(
        offset_of!(TeamJoinActionParams, server_extension),
        size_of::<StringView>()
    );
}
