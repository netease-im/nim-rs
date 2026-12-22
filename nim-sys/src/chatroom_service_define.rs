use crate::*;

pub mod chatroom_event {
    pub const RECEIVE_MESSAGES: i32 = 1;
    pub const CHATROOM_MEMBER_ENTER: i32 = 2;
    pub const CHATROOM_MEMBER_EXIT: i32 = 3;
    pub const CHATROOM_MEMBER_ROLE_UPDATED: i32 = 4;
    pub const CHATROOM_MEMBER_INFO_UPDATED: i32 = 5;
    pub const SELF_CHAT_BANNED_UPDATED: i32 = 6;
    pub const SELF_TEMP_CHAT_BANNED_UPDATED: i32 = 7;
    pub const CHATROOM_INFO_UPDATED: i32 = 8;
    pub const CHATROOM_CHAT_BANNED_UPDATED: i32 = 9;
    pub const MESSAGE_REVOKED_NOTIFICATION: i32 = 10;
    pub const CHATROOM_TAGS_UPDATED: i32 = 11;
    pub const SEND_MESSAGE: i32 = 12;
}

#[repr(C)]
pub struct ChatroomMessageConfig {
    pub history_enabled: u8,
    pub high_priority: u8,
}
#[repr(C)]
pub struct UserInfoConfig {
    pub user_info_timestamp: u64,
    pub sender_nick: StringView,
    pub sender_avatar: StringView,
    pub sender_extension: StringView,
}
#[repr(C)]
pub struct ChatroomMessage {
    pub message_client_id: StringView,
    pub sender_client_type: i32,
    pub create_time: u64,
    pub sender_id: StringView,
    pub room_id: StringView,
    pub is_self: u8,
    pub attachment_upload_state: i32,
    pub sending_state: i32,
    pub message_type: i32,
    pub sub_type: u32,
    pub text: StringView,
    pub attachment: *const MessageAttachment,
    pub server_extension: StringView,
    pub callback_extension: StringView,
    pub route_config: MessageRouteConfig,
    pub antispam_config: MessageAntispamConfig,
    pub notify_target_tags: StringView,
    pub message_config: ChatroomMessageConfig,
    pub user_info_config: UserInfoConfig,
    pub location_info: *const LocationInfo,
}
#[repr(C)]
pub struct SendChatroomMessageParams {
    pub message_config: ChatroomMessageConfig,
    pub route_config: MessageRouteConfig,
    pub antispam_config: MessageAntispamConfig,
    pub client_antispam_enabled: u8,
    pub client_antispam_replace: StringView,
    pub receiver_ids: StringList,
    pub notify_target_tags: StringView,
    pub location_info: *const LocationInfo,
}
#[repr(C)]
pub struct SendChatroomMessageResult {
    pub message: ChatroomMessage,
    pub antispam_result: StringView,
    pub client_antispam_result: *const ClientAntispamResult,
}
#[repr(C)]
pub struct ChatroomMemberRoleList {
    pub data: *const i32,
    pub len: usize,
}
#[repr(C)]
pub struct ChatroomMemberQueryOption {
    pub member_roles: ChatroomMemberRoleList,
    pub only_blocked: u8,
    pub only_chat_banned: u8,
    pub only_online: u8,
    pub page_token: StringView,
    pub limit: u32,
}
#[repr(C)]
pub struct ChatroomMemberList {
    pub data: *const ChatroomMember,
    pub len: usize,
}
#[repr(C)]
pub struct ChatroomMemberListResult {
    pub page_token: StringView,
    pub finished: u8,
    pub member_list: ChatroomMemberList,
}
#[repr(C)]
pub struct ChatroomMessageListOption {
    pub direction: i32,
    pub message_types: MessageTypeList,
    pub begin_time: u64,
    pub limit: u32,
}
#[repr(C)]
pub struct ChatroomMessageList {
    pub data: *const ChatroomMessage,
    pub len: usize,
}
#[repr(C)]
pub struct ChatroomMemberRoleUpdateParams {
    pub member_role: i32,
    pub member_level: *const u32,
    pub notification_extension: StringView,
}
#[repr(C)]
pub struct ChatroomSelfMemberUpdateParams {
    pub room_nick: StringView,
    pub room_avatar: StringView,
    pub server_extension: StringView,
    pub notification_enabled: u8,
    pub notification_extension: StringView,
    pub persistence: u8,
}
#[repr(C)]
pub struct ChatroomTagTempChatBannedParams {
    pub target_tag: StringView,
    pub notify_target_tags: StringView,
    pub duration: u64,
    pub notification_enabled: u8,
    pub notification_extension: StringView,
}
#[repr(C)]
pub struct ChatroomTagMemberOption {
    pub tag: StringView,
    pub page_token: StringView,
    pub limit: u32,
}
#[repr(C)]
pub struct ChatroomTagsUpdateParams {
    pub tags: *const StringList,
    pub notify_target_tags: StringView,
    pub notification_enabled: u8,
    pub notification_extension: StringView,
}
#[repr(C)]
pub struct ChatroomTagMessageOption {
    pub tags: StringList,
    pub message_types: MessageTypeList,
    pub begin_time: u64,
    pub end_time: u64,
    pub limit: u32,
    pub direction: i32,
}

#[repr(C)]
pub struct ChatroomListenerHandle {
    _private: [u8; 0],
}

#[repr(C)]
pub struct ChatroomMessageCustomAttachmentParserHandle {
    _private: [u8; 0],
}

#[repr(C)]
pub struct ChatroomListener {
    pub has_listener: Option<unsafe extern "C" fn(i32, *mut std::ffi::c_void) -> u8>,
    pub on_receive_messages:
        Option<unsafe extern "C" fn(crate::ChatroomMessageList, *mut std::ffi::c_void)>,
    pub on_chatroom_member_enter:
        Option<unsafe extern "C" fn(crate::ChatroomMember, *mut std::ffi::c_void)>,
    pub on_chatroom_member_exit:
        Option<unsafe extern "C" fn(crate::StringView, *mut std::ffi::c_void)>,
    pub on_chatroom_member_role_updated:
        Option<unsafe extern "C" fn(i32, crate::ChatroomMember, *mut std::ffi::c_void)>,
    pub on_chatroom_member_info_updated:
        Option<unsafe extern "C" fn(crate::ChatroomMember, *mut std::ffi::c_void)>,
    pub on_self_chat_banned_updated: Option<unsafe extern "C" fn(u8, *mut std::ffi::c_void)>,
    pub on_self_temp_chat_banned_updated:
        Option<unsafe extern "C" fn(u8, u64, *mut std::ffi::c_void)>,
    pub on_chatroom_info_updated:
        Option<unsafe extern "C" fn(crate::ChatroomInfo, *mut std::ffi::c_void)>,
    pub on_chatroom_chat_banned_updated: Option<unsafe extern "C" fn(u8, *mut std::ffi::c_void)>,
    pub on_message_revoked_notification:
        Option<unsafe extern "C" fn(crate::StringView, u64, *mut std::ffi::c_void)>,
    pub on_chatroom_tags_updated:
        Option<unsafe extern "C" fn(crate::StringList, *mut std::ffi::c_void)>,
    pub on_send_message:
        Option<unsafe extern "C" fn(crate::ChatroomMessage, *mut std::ffi::c_void)>,
    pub release: Option<unsafe extern "C" fn(*mut std::ffi::c_void)>,
    pub user_data: *mut std::ffi::c_void,
}
