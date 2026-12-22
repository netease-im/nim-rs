use crate::{StringList, StringView};
use std::ffi::c_void;

pub type ChatroomCredentialCallback = unsafe extern "C" fn(
    StringView,
    StringView,
    unsafe extern "C" fn(StringView, *mut c_void),
    *mut c_void,
    *mut c_void,
);

pub type ChatroomLinkCallback = unsafe extern "C" fn(
    StringView,
    StringView,
    unsafe extern "C" fn(StringList, *mut c_void),
    *mut c_void,
    *mut c_void,
);

#[repr(C)]
pub struct ChatroomCredentialProvider {
    pub get: Option<ChatroomCredentialCallback>,
    pub retain: Option<unsafe extern "C" fn(*mut c_void) -> *mut c_void>,
    pub release: Option<unsafe extern "C" fn(*mut c_void)>,
    pub user_data: *mut c_void,
}

#[repr(C)]
pub struct ChatroomLinkProvider {
    pub get: Option<ChatroomLinkCallback>,
    pub retain: Option<unsafe extern "C" fn(*mut c_void) -> *mut c_void>,
    pub release: Option<unsafe extern "C" fn(*mut c_void)>,
    pub user_data: *mut c_void,
}
