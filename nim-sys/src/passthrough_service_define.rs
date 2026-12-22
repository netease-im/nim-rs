use crate::StringView;

pub mod passthrough_event {
    pub const PROXY_NOTIFY: i32 = 1;
}

#[repr(C)]
pub struct ProxyRequest {
    pub path: StringView,
    pub method: i32,
    pub zone: StringView,
    pub header: StringView,
    pub body: StringView,
}

#[repr(C)]
pub struct ProxyResponse {
    pub header: StringView,
    pub body: StringView,
}

#[repr(C)]
pub struct ProxyNotify {
    pub from_account_id: StringView,
    pub body: StringView,
    pub time: i64,
}

#[repr(C)]
pub struct PassthroughListenerHandle {
    _private: [u8; 0],
}

#[repr(C)]
pub struct PassthroughListener {
    pub has_listener: Option<unsafe extern "C" fn(i32, *mut std::ffi::c_void) -> u8>,
    pub on_proxy_notify: Option<unsafe extern "C" fn(&crate::ProxyNotify, *mut std::ffi::c_void)>,
    pub release: Option<unsafe extern "C" fn(*mut std::ffi::c_void)>,
    pub user_data: *mut std::ffi::c_void,
}
