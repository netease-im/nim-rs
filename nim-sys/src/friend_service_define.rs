use crate::*;

pub mod friend_event {
    pub const FRIEND_ADDED: i32 = 1;
    pub const FRIEND_DELETED: i32 = 2;
    pub const FRIEND_ADD_APPLICATION: i32 = 3;
    pub const FRIEND_ADD_REJECTED: i32 = 4;
    pub const FRIEND_INFO_CHANGED: i32 = 5;
}

#[repr(C)]
pub struct FriendAddParams {
    pub add_mode: i32,
    pub postscript: StringView,
}
#[repr(C)]
pub struct FriendDeleteParams {
    pub delete_alias: u8,
}
#[repr(C)]
pub struct FriendAddApplication {
    pub server_id: StringView,
    pub applicant_account_id: StringView,
    pub recipient_account_id: StringView,
    pub operator_account_id: StringView,
    pub postscript: StringView,
    pub status: i32,
    pub timestamp: u64,
    pub update_timestamp: u64,
    pub read: u8,
    pub postscript_history: PostscriptList,
}
#[repr(C)]
pub struct FriendSetParams {
    pub alias: StringView,
    pub server_extension: StringView,
}
#[repr(C)]
pub struct Friend {
    pub account_id: StringView,
    pub alias: StringView,
    pub server_extension: StringView,
    pub customer_extension: StringView,
    pub create_time: *const u64,
    pub update_time: *const u64,
    pub user_profile: User,
    pub flag: *const u32,
    pub beflag: *const u32,
}
#[repr(C)]
pub struct FriendList {
    pub data: *const Friend,
    pub len: usize,
}
#[repr(C)]
pub struct FriendAddApplicationStatusList {
    pub data: *const i32,
    pub len: usize,
}
#[repr(C)]
pub struct FriendAddApplicationQueryOption {
    pub offset: u64,
    pub limit: u32,
    pub status: FriendAddApplicationStatusList,
}
#[repr(C)]
pub struct FriendAddApplicationList {
    pub data: *const FriendAddApplication,
    pub len: usize,
}
#[repr(C)]
pub struct FriendAddApplicationResult {
    pub infos: FriendAddApplicationList,
    pub offset: u64,
    pub finished: u8,
}
#[repr(C)]
pub struct FriendSearchOption {
    pub keyword: StringView,
    pub search_alias: u8,
    pub search_account_id: u8,
}
#[repr(C)]
pub struct FriendClearAddApplicationOption {
    pub timestamp: i64,
    pub r#type: i32,
}

#[repr(C)]
pub struct FriendListenerHandle {
    _private: [u8; 0],
}

#[repr(C)]
pub struct FriendListener {
    pub has_listener: Option<unsafe extern "C" fn(i32, *mut std::ffi::c_void) -> u8>,
    pub on_friend_added: Option<unsafe extern "C" fn(crate::Friend, *mut std::ffi::c_void)>,
    pub on_friend_deleted:
        Option<unsafe extern "C" fn(crate::StringView, i32, *mut std::ffi::c_void)>,
    pub on_friend_add_application:
        Option<unsafe extern "C" fn(crate::FriendAddApplication, *mut std::ffi::c_void)>,
    pub on_friend_add_rejected:
        Option<unsafe extern "C" fn(crate::FriendAddApplication, *mut std::ffi::c_void)>,
    pub on_friend_info_changed: Option<unsafe extern "C" fn(crate::Friend, *mut std::ffi::c_void)>,
    pub release: Option<unsafe extern "C" fn(*mut std::ffi::c_void)>,
    pub user_data: *mut std::ffi::c_void,
}
