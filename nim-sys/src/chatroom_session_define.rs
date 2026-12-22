use crate::*;

pub mod chatroom_client_event {
    pub const CHATROOM_STATUS: i32 = 1;
    pub const CHATROOM_ENTERED: i32 = 2;
    pub const CHATROOM_EXITED: i32 = 3;
    pub const CHATROOM_KICKED: i32 = 4;
}

#[repr(C)]
pub struct ChatroomLoginOption {
    pub auth_type: i32,
    pub token_provider: *const ChatroomCredentialProvider,
    pub login_extension_provider: *const ChatroomCredentialProvider,
    pub route_config: RouteConfig,
}
#[repr(C)]
pub struct ChatroomTagConfig {
    pub tags: StringList,
    pub notify_target_tags: StringView,
}
#[repr(C)]
pub struct ChatroomEnterParams {
    pub account_id: StringView,
    pub token: StringView,
    pub room_nick: StringView,
    pub room_avatar: StringView,
    pub timeout: u64,
    pub login_option: ChatroomLoginOption,
    pub anonymous_mode: u8,
    pub link_provider: *const ChatroomLinkProvider,
    pub server_extension: StringView,
    pub notification_extension: StringView,
    pub tag_config: ChatroomTagConfig,
    pub location_config: *const ChatroomLocationConfig,
    pub antispam_config: AntispamConfig,
}
#[repr(C)]
pub struct ChatroomEnterResult {
    pub chatroom: ChatroomInfo,
    pub self_member: ChatroomMember,
}
#[repr(C)]
pub struct ChatroomKickedInfo {
    pub kicked_reason: i32,
    pub server_extension: StringView,
}

#[repr(C)]
pub struct ChatroomClientListenerHandle {
    _private: [u8; 0],
}

#[repr(C)]
pub struct ChatroomClientListener {
    pub has_listener: Option<unsafe extern "C" fn(i32, *mut std::ffi::c_void) -> u8>,
    pub on_chatroom_status:
        Option<unsafe extern "C" fn(i32, *const crate::Error, *mut std::ffi::c_void)>,
    pub on_chatroom_entered: Option<unsafe extern "C" fn(*mut std::ffi::c_void)>,
    pub on_chatroom_exited:
        Option<unsafe extern "C" fn(*const crate::Error, *mut std::ffi::c_void)>,
    pub on_chatroom_kicked:
        Option<unsafe extern "C" fn(crate::ChatroomKickedInfo, *mut std::ffi::c_void)>,
    pub release: Option<unsafe extern "C" fn(*mut std::ffi::c_void)>,
    pub user_data: *mut std::ffi::c_void,
}
