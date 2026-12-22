use crate::{RouteConfig, StringView};

pub mod auth_event {
    pub const LOGIN_STATUS: i32 = 1;
    pub const LOGIN_FAILED: i32 = 2;
    pub const KICKED_OFFLINE: i32 = 3;
    pub const LOGIN_CLIENT_CHANGED: i32 = 4;
    pub const CONNECT_STATUS: i32 = 5;
    pub const DISCONNECTED: i32 = 6;
    pub const CONNECT_FAILED: i32 = 7;
    pub const DATA_SYNC: i32 = 8;
    pub const CONNECT_QUALITY: i32 = 9;
}

#[repr(C)]
pub struct LoginClient {
    pub r#type: i32,
    pub os: StringView,
    pub timestamp: u64,
    pub custom_tag: StringView,
    pub custom_client_type: u32,
    pub client_id: StringView,
    pub client_ip: StringView,
}

#[repr(C)]
pub struct KickedOfflineDetail {
    pub reason: i32,
    pub reason_desc: StringView,
    pub client_type: i32,
    pub custom_client_type: u32,
}

#[repr(C)]
pub struct DataSyncDetail {
    pub r#type: i32,
    pub state: i32,
}

#[repr(C)]
pub struct ConnectQualityInfo {
    pub state: i32,
    pub reason: i32,
    pub probe_count: u32,
    pub timeout: u32,
}

#[repr(C)]
pub struct LoginOption {
    pub retry_count: u32,
    pub timeout: u64,
    pub force_mode: u8,
    pub auth_type: i32,
    pub providers: *const LoginProviders,
    pub sync_level: i32,
    pub route_config: RouteConfig,
    pub ai_bot: u32,
}

pub type LoginCredentialProvider = unsafe extern "C" fn(
    StringView,
    unsafe extern "C" fn(StringView, *mut std::ffi::c_void),
    *mut std::ffi::c_void,
    *mut std::ffi::c_void,
);
#[repr(C)]
pub struct LoginProviders {
    pub token_provider: Option<LoginCredentialProvider>,
    pub login_extension_provider: Option<LoginCredentialProvider>,
    pub user_data: *mut std::ffi::c_void,
    pub release: Option<unsafe extern "C" fn(*mut std::ffi::c_void)>,
}

#[repr(C)]
pub struct LoginListenerHandle {
    _private: [u8; 0],
}

#[repr(C)]
pub struct LoginListener {
    pub has_listener: Option<unsafe extern "C" fn(i32, *mut std::ffi::c_void) -> u8>,
    pub on_login_status: Option<unsafe extern "C" fn(i32, *mut std::ffi::c_void)>,
    pub on_login_failed: Option<unsafe extern "C" fn(&crate::Error, *mut std::ffi::c_void)>,
    pub on_kicked_offline:
        Option<unsafe extern "C" fn(&crate::KickedOfflineDetail, *mut std::ffi::c_void)>,
    pub on_login_client_changed:
        Option<unsafe extern "C" fn(i32, *const crate::LoginClient, usize, *mut std::ffi::c_void)>,
    pub release: Option<unsafe extern "C" fn(*mut std::ffi::c_void)>,
    pub user_data: *mut std::ffi::c_void,
}

#[repr(C)]
pub struct LoginDetailListenerHandle {
    _private: [u8; 0],
}

#[repr(C)]
pub struct LoginDetailListener {
    pub has_listener: Option<unsafe extern "C" fn(i32, *mut std::ffi::c_void) -> u8>,
    pub on_connect_status: Option<unsafe extern "C" fn(i32, *mut std::ffi::c_void)>,
    pub on_disconnected: Option<unsafe extern "C" fn(Option<&crate::Error>, *mut std::ffi::c_void)>,
    pub on_connect_failed: Option<unsafe extern "C" fn(&crate::Error, *mut std::ffi::c_void)>,
    pub on_data_sync:
        Option<unsafe extern "C" fn(i32, i32, Option<&crate::Error>, *mut std::ffi::c_void)>,
    pub on_connect_quality:
        Option<unsafe extern "C" fn(&crate::ConnectQualityInfo, *mut std::ffi::c_void)>,
    pub release: Option<unsafe extern "C" fn(*mut std::ffi::c_void)>,
    pub user_data: *mut std::ffi::c_void,
}
