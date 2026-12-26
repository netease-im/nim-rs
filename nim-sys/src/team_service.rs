use crate::*;
use std::ffi::c_void;
extern "C" {
    pub fn nim_team_service_add_team_listener(
        listener: *const crate::TeamListener,
        handle: *mut *mut crate::TeamListenerHandle,
    ) -> crate::Error;
    pub fn nim_team_service_remove_team_listener(
        handle: *const crate::TeamListenerHandle,
    ) -> crate::Error;
    pub fn nim_team_service_release_team_listener(handle: *mut crate::TeamListenerHandle);
    pub fn nim_team_service_create_team(
        create_team_params: *const CreateTeamParams,
        invitee_account_ids: StringList,
        postscript: StringView,
        antispam_config: *const AntispamConfig,
        success: Option<unsafe extern "C" fn(*const crate::CreateTeamResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_update_team_info(
        team_id: StringView,
        team_type: i32,
        update_team_info_params: *const UpdateTeamInfoParams,
        antispam_config: *const AntispamConfig,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_leave_team(
        team_id: StringView,
        team_type: i32,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_get_team_info(
        team_id: StringView,
        team_type: i32,
        success: Option<unsafe extern "C" fn(*const crate::Team, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_get_team_info_by_ids(
        team_ids: StringList,
        team_type: i32,
        success: Option<unsafe extern "C" fn(*const crate::TeamList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_get_team_info_from_cloud(
        team_id: StringView,
        team_type: i32,
        success: Option<unsafe extern "C" fn(*const crate::Team, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_dismiss_team(
        team_id: StringView,
        team_type: i32,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_invite_member(
        team_id: StringView,
        team_type: i32,
        invitee_account_ids: StringList,
        postscript: StringView,
        success: Option<unsafe extern "C" fn(crate::StringList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_invite_member_ex(
        team_id: StringView,
        team_type: i32,
        invitee_params: *const TeamInviteParams,
        success: Option<unsafe extern "C" fn(crate::StringList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_accept_invitation(
        invitation_info: *const TeamJoinActionInfo,
        success: Option<unsafe extern "C" fn(*const crate::Team, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_accept_invitation_ex(
        invitation_info: *const TeamJoinActionInfo,
        params: *const TeamJoinActionParams,
        success: Option<unsafe extern "C" fn(*const crate::Team, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_reject_invitation(
        invitation_info: *const TeamJoinActionInfo,
        postscript: StringView,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_reject_invitation_ex(
        invitation_info: *const TeamJoinActionInfo,
        params: *const TeamJoinActionParams,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_kick_member(
        team_id: StringView,
        team_type: i32,
        member_account_ids: StringList,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_apply_join_team(
        team_id: StringView,
        team_type: i32,
        postscript: StringView,
        success: Option<unsafe extern "C" fn(*const crate::Team, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_apply_join_team_ex(
        team_id: StringView,
        team_type: i32,
        params: *const TeamJoinActionParams,
        success: Option<unsafe extern "C" fn(*const crate::Team, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_accept_join_application(
        application_info: *const TeamJoinActionInfo,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_accept_join_application_ex(
        application_info: *const TeamJoinActionInfo,
        params: *const TeamJoinActionParams,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_reject_join_application(
        application_info: *const TeamJoinActionInfo,
        postscript: StringView,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_reject_join_application_ex(
        application_info: *const TeamJoinActionInfo,
        params: *const TeamJoinActionParams,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_update_team_member_role(
        team_id: StringView,
        team_type: i32,
        member_account_id: StringList,
        member_role: i32,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_transfer_team_owner(
        team_id: StringView,
        team_type: i32,
        account_id: StringView,
        leave: u8,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_update_self_team_member_info(
        team_id: StringView,
        team_type: i32,
        member_info_params: *const UpdateSelfMemberInfoParams,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_update_team_member_nick(
        team_id: StringView,
        team_type: i32,
        account_id: StringView,
        team_nick: StringView,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_update_team_member_nick_ex(
        team_id: StringView,
        team_type: i32,
        nick_params: *const UpdateMemberNickParams,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_set_team_chat_banned_mode(
        team_id: StringView,
        team_type: i32,
        chat_banned_mode: i32,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_set_team_member_chat_banned_status(
        team_id: StringView,
        team_type: i32,
        account_id: StringView,
        chat_banned: u8,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_get_joined_team_list(
        team_types: TeamTypeList,
        success: Option<unsafe extern "C" fn(*const crate::TeamList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_get_joined_team_count(
        team_types: TeamTypeList,
        result: *mut u32,
    ) -> crate::Error;
    pub fn nim_team_service_get_owner_team_list(
        team_types: TeamTypeList,
        success: Option<unsafe extern "C" fn(*const crate::TeamList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_get_manager_team_list(
        team_types: TeamTypeList,
        success: Option<unsafe extern "C" fn(*const crate::TeamList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_get_team_member_list(
        team_id: StringView,
        team_type: i32,
        query_option: *const TeamMemberQueryOption,
        success: Option<unsafe extern "C" fn(*const crate::TeamMemberListResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_get_team_member_list_by_ids(
        team_id: StringView,
        team_type: i32,
        account_ids: StringList,
        success: Option<unsafe extern "C" fn(*const crate::TeamMemberList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_get_team_member_invitor(
        team_id: StringView,
        team_type: i32,
        account_ids: StringList,
        success: Option<unsafe extern "C" fn(*const crate::StringMap, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_get_team_join_action_info_list(
        option: *const TeamJoinActionInfoQueryOption,
        success: Option<unsafe extern "C" fn(*const crate::TeamJoinActionInfoResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_search_team_by_keyword(
        keyword: StringView,
        success: Option<unsafe extern "C" fn(*const crate::TeamList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_search_teams(
        params: *const TeamSearchParams,
        success: Option<unsafe extern "C" fn(*const crate::TeamList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_search_team_members(
        option: *const TeamMemberSearchOption,
        success: Option<unsafe extern "C" fn(*const crate::TeamMemberListResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_search_team_members_ex(
        params: *const SearchTeamMemberParams,
        success: Option<
            unsafe extern "C" fn(*const crate::TeamReferTeamMemberListMap, *mut c_void),
        >,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_add_team_members_follow(
        team_id: StringView,
        team_type: i32,
        account_ids: StringList,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_remove_team_members_follow(
        team_id: StringView,
        team_type: i32,
        account_ids: StringList,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_clear_all_team_join_action_info(
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_clear_all_team_join_action_info_ex(
        option: *const TeamClearJoinActionInfoOption,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_delete_team_join_action_info(
        application_info: *const TeamJoinActionInfo,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_get_joined_team_members(
        team_types: TeamTypeList,
        success: Option<unsafe extern "C" fn(*const crate::TeamMemberList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_get_team_join_action_info_unread_count(
        success: Option<unsafe extern "C" fn(u32, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_team_service_set_team_join_action_info_read(
        application_info: *const TeamJoinActionInfo,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
}
