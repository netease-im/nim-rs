use crate::{StringList, StringView};

pub mod subscription_event {
    pub const USER_STATUS_CHANGED: i32 = 1;
}

#[repr(C)]
pub struct SubscribeUserStatusOption {
    pub account_ids: StringList,
    pub duration: u32,
    pub immediate_sync: u8,
}

#[repr(C)]
pub struct UnsubscribeUserStatusOption {
    pub account_ids: StringList,
}

#[repr(C)]
pub struct CustomUserStatusParams {
    pub status_type: u32,
    pub duration: u32,
    pub extension: StringView,
    pub online_only: u8,
    pub multi_sync: u8,
}

#[repr(C)]
pub struct CustomUserStatusPublishResult {
    pub unique_id: StringView,
    pub server_id: StringView,
    pub publish_time: i64,
}

#[repr(C)]
pub struct UserStatusSubscribeResult {
    pub account_id: StringView,
    pub duration: u32,
    pub subscribe_time: i64,
}

#[repr(C)]
pub struct UserStatus {
    pub account_id: StringView,
    pub status_type: u32,
    pub client_type: i32,
    pub publish_time: i64,
    pub unique_id: StringView,
    pub duration: *const u32,
    pub extension: StringView,
    pub server_extension: StringView,
}

#[repr(C)]
pub struct SubscribeListenerHandle {
    _private: [u8; 0],
}

#[repr(C)]
pub struct SubscribeListener {
    pub has_listener: Option<unsafe extern "C" fn(i32, *mut std::ffi::c_void) -> u8>,
    pub on_user_status_changed:
        Option<unsafe extern "C" fn(*const crate::UserStatus, usize, *mut std::ffi::c_void)>,
    pub release: Option<unsafe extern "C" fn(*mut std::ffi::c_void)>,
    pub user_data: *mut std::ffi::c_void,
}
