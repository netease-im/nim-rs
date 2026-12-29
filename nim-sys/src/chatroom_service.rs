use crate::*;
use std::ffi::c_void;
bridge_api! {
    pub fn nim_chatroom_service_add_chatroom_listener(
        instance_id: u32,
        listener: *const crate::ChatroomListener,
        handle: *mut *mut crate::ChatroomListenerHandle,
    ) -> crate::Error;
    pub fn nim_chatroom_service_remove_chatroom_listener(
        instance_id: u32,
        handle: *const crate::ChatroomListenerHandle,
    ) -> crate::Error;
    pub fn nim_chatroom_service_release_chatroom_listener(
        handle: *mut crate::ChatroomListenerHandle,
    );
    pub fn nim_chatroom_service_send_message(
        instance_id: u32,
        message: *const ChatroomMessage,
        params: *const SendChatroomMessageParams,
        success: Option<unsafe extern "C" fn(*const crate::SendChatroomMessageResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        progress: Option<unsafe extern "C" fn(u32, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_chatroom_service_cancel_message_attachment_upload(
        instance_id: u32,
        message: *const ChatroomMessage,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_chatroom_service_get_member_list_by_option(
        instance_id: u32,
        query_option: *const ChatroomMemberQueryOption,
        success: Option<unsafe extern "C" fn(*const crate::ChatroomMemberListResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_chatroom_service_get_message_list(
        instance_id: u32,
        option: *const ChatroomMessageListOption,
        success: Option<unsafe extern "C" fn(*const crate::ChatroomMessageList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_chatroom_service_update_member_role(
        instance_id: u32,
        account_id: StringView,
        upadate_params: *const ChatroomMemberRoleUpdateParams,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_chatroom_service_set_member_blocked_status(
        instance_id: u32,
        account_id: StringView,
        blocked: u8,
        notification_extension: StringView,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_chatroom_service_set_member_chat_banned_status(
        instance_id: u32,
        account_id: StringView,
        chat_banned: u8,
        notification_extension: StringView,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_chatroom_service_set_member_temp_chat_banned(
        instance_id: u32,
        account_id: StringView,
        temp_chat_banned_duration: u64,
        notification_enabled: u8,
        notification_extension: StringView,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_chatroom_service_update_chatroom_info(
        instance_id: u32,
        update_params: *const ChatroomUpdateParams,
        antispam_config: *const AntispamConfig,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_chatroom_service_update_self_member_info(
        instance_id: u32,
        update_params: *const ChatroomSelfMemberUpdateParams,
        antispam_config: *const AntispamConfig,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_chatroom_service_get_member_by_ids(
        instance_id: u32,
        account_ids: StringList,
        success: Option<unsafe extern "C" fn(*const crate::ChatroomMemberList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_chatroom_service_kick_member(
        instance_id: u32,
        account_id: StringView,
        notification_extension: StringView,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_chatroom_service_set_temp_chat_banned_by_tag(
        instance_id: u32,
        params: *const ChatroomTagTempChatBannedParams,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_chatroom_service_get_member_list_by_tag(
        instance_id: u32,
        option: *const ChatroomTagMemberOption,
        success: Option<unsafe extern "C" fn(*const crate::ChatroomMemberListResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_chatroom_service_get_member_count_by_tag(
        instance_id: u32,
        tag: StringView,
        success: Option<unsafe extern "C" fn(u64, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_chatroom_service_update_chatroom_location_info(
        instance_id: u32,
        location_config: *const ChatroomLocationConfig,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_chatroom_service_update_chatroom_tags(
        instance_id: u32,
        update_params: *const ChatroomTagsUpdateParams,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_chatroom_service_get_message_list_by_tag(
        instance_id: u32,
        message_option: *const ChatroomTagMessageOption,
        success: Option<unsafe extern "C" fn(*const crate::ChatroomMessageList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
}
