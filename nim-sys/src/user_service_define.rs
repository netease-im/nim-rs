use crate::*;

pub mod user_event {
    pub const USER_PROFILE_CHANGED: i32 = 1;
    pub const BLOCK_LIST_ADDED: i32 = 2;
    pub const BLOCK_LIST_REMOVED: i32 = 3;
}

#[repr(C)]
pub struct UserList {
    pub data: *const User,
    pub len: usize,
}
#[repr(C)]
pub struct UserUpdateParams {
    pub name: StringView,
    pub avatar: StringView,
    pub sign: StringView,
    pub email: StringView,
    pub birthday: StringView,
    pub mobile: StringView,
    pub gender: *const u32,
    pub server_extension: StringView,
}
#[repr(C)]
pub struct UserSearchOption {
    pub keyword: StringView,
    pub search_name: u8,
    pub search_account_id: u8,
    pub search_mobile: u8,
}

#[repr(C)]
pub struct UserListenerHandle {
    _private: [u8; 0],
}

#[repr(C)]
pub struct UserListener {
    pub has_listener: Option<unsafe extern "C" fn(i32, *mut std::ffi::c_void) -> u8>,
    pub on_user_profile_changed:
        Option<unsafe extern "C" fn(crate::UserList, *mut std::ffi::c_void)>,
    pub on_block_list_added: Option<unsafe extern "C" fn(crate::User, *mut std::ffi::c_void)>,
    pub on_block_list_removed:
        Option<unsafe extern "C" fn(crate::StringView, *mut std::ffi::c_void)>,
    pub release: Option<unsafe extern "C" fn(*mut std::ffi::c_void)>,
    pub user_data: *mut std::ffi::c_void,
}
