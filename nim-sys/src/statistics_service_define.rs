use crate::*;

pub mod statistics_event {
    pub const DATABASE_EXCEPTION: i32 = 1;
    pub const LBS_REQUEST_TRANSACTION: i32 = 2;
    pub const CONNECT_RECORD: i32 = 3;
}

#[repr(C)]
pub struct DatabaseInfo {
    pub path: StringView,
    pub name: StringView,
    pub size: u64,
}
#[repr(C)]
pub struct DatabaseInfoList {
    pub data: *const DatabaseInfo,
    pub len: usize,
}
#[repr(C)]
pub struct LbsResponse {
    pub name: StringView,
    pub lbs: StringView,
    pub backup: StringView,
    pub nos: StringView,
    pub default_link: StringList,
    pub httpdns: StringList,
    pub nosdl: StringList,
    pub link: StringList,
    pub weblink: StringList,
    pub quiclink: StringList,
    pub tlslink: StringList,
}
#[repr(C)]
pub struct LbsRecord {
    pub code: i32,
    pub duration: u32,
    pub response: *const LbsResponse,
    pub index: u32,
    pub message: StringView,
    pub request_time: i64,
    pub request_url: StringView,
    pub use_http_dns: u8,
}
#[repr(C)]
pub struct LbsRecordList {
    pub data: *const LbsRecord,
    pub len: usize,
}
#[repr(C)]
pub struct LbsTransaction {
    pub start_time: i64,
    pub end_time: i64,
    pub succeed: u8,
    pub records: LbsRecordList,
}
#[repr(C)]
pub struct ConnectionErrorDetail {
    pub code: *const i64,
    pub description: StringView,
}
#[repr(C)]
pub struct ConnectionInfo {
    pub r#type: i32,
    pub family: i32,
    pub target: StringView,
    pub ip_address: StringView,
    pub tls_verify_hostname: StringView,
    pub code: u32,
    pub error_detail: *const ConnectionErrorDetail,
}

#[repr(C)]
pub struct StatisticsListenerHandle {
    _private: [u8; 0],
}

#[repr(C)]
pub struct StatisticsListener {
    pub has_listener: Option<unsafe extern "C" fn(i32, *mut std::ffi::c_void) -> u8>,
    pub on_database_exception: Option<unsafe extern "C" fn(crate::Error, *mut std::ffi::c_void)>,
    pub on_lbs_request_transaction:
        Option<unsafe extern "C" fn(crate::LbsTransaction, *mut std::ffi::c_void)>,
    pub on_connect_record:
        Option<unsafe extern "C" fn(crate::ConnectionInfo, *mut std::ffi::c_void)>,
    pub release: Option<unsafe extern "C" fn(*mut std::ffi::c_void)>,
    pub user_data: *mut std::ffi::c_void,
}
