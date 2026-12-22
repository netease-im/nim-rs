use crate::*;

pub mod signalling_service_event {
    pub const ONLINE_EVENT: i32 = 1;
    pub const OFFLINE_EVENT: i32 = 2;
    pub const MULTI_CLIENT_EVENT: i32 = 3;
    pub const SYNC_ROOM_INFO_LIST: i32 = 4;
}

#[repr(C)]
pub struct SignallingConfig {
    pub offline_enabled: u8,
    pub unread_enabled: u8,
    pub self_uid: *const i64,
}
#[repr(C)]
pub struct SignallingPushConfig {
    pub push_enabled: u8,
    pub push_title: StringView,
    pub push_content: StringView,
    pub push_payload: StringView,
    pub push_nick_enabled: u8,
}
#[repr(C)]
pub struct SignallingRtcConfig {
    pub rtc_channel_name: StringView,
    pub rtc_token_ttl: *const u32,
    pub rtc_params: StringView,
}
#[repr(C)]
pub struct SignallingCallParams {
    pub callee_account_id: StringView,
    pub request_id: StringView,
    pub channel_type: i32,
    pub channel_name: StringView,
    pub channel_extension: StringView,
    pub server_extension: StringView,
    pub signalling_config: *const SignallingConfig,
    pub push_config: *const SignallingPushConfig,
    pub rtc_config: *const SignallingRtcConfig,
}
#[repr(C)]
pub struct SignallingChannelInfo {
    pub channel_id: StringView,
    pub channel_type: i32,
    pub channel_name: StringView,
    pub channel_extension: StringView,
    pub create_time: i64,
    pub expire_time: i64,
    pub creator_account_id: StringView,
    pub channel_valid: u8,
}
#[repr(C)]
pub struct SignallingMember {
    pub account_id: StringView,
    pub uid: i64,
    pub join_time: i64,
    pub expire_time: i64,
    pub device_id: StringView,
}
#[repr(C)]
pub struct SignallingMemberList {
    pub data: *const SignallingMember,
    pub len: usize,
}
#[repr(C)]
pub struct SignallingRoomInfo {
    pub channel_info: SignallingChannelInfo,
    pub members: SignallingMemberList,
}
#[repr(C)]
pub struct SignallingRtcInfo {
    pub rtc_token: StringView,
    pub rtc_token_ttl: *const u32,
    pub rtc_params: StringView,
}
#[repr(C)]
pub struct SignallingCallResult {
    pub room_info: SignallingRoomInfo,
    pub rtc_info: *const SignallingRtcInfo,
    pub call_status: i32,
}
#[repr(C)]
pub struct SignallingCallSetupParams {
    pub channel_id: StringView,
    pub caller_account_id: StringView,
    pub request_id: StringView,
    pub server_extension: StringView,
    pub signalling_config: *const SignallingConfig,
    pub rtc_config: *const SignallingRtcConfig,
}
#[repr(C)]
pub struct SignallingCallSetupResult {
    pub room_info: SignallingRoomInfo,
    pub rtc_info: *const SignallingRtcInfo,
    pub call_status: *const u32,
}
#[repr(C)]
pub struct SignallingJoinParams {
    pub channel_id: StringView,
    pub server_extension: StringView,
    pub signalling_config: *const SignallingConfig,
    pub rtc_config: *const SignallingRtcConfig,
}
#[repr(C)]
pub struct SignallingJoinResult {
    pub room_info: SignallingRoomInfo,
    pub rtc_info: *const SignallingRtcInfo,
}
#[repr(C)]
pub struct SignallingInviteParams {
    pub channel_id: StringView,
    pub invitee_account_id: StringView,
    pub request_id: StringView,
    pub server_extension: StringView,
    pub signalling_config: *const SignallingConfig,
    pub push_config: *const SignallingPushConfig,
}
#[repr(C)]
pub struct SignallingCancelInviteParams {
    pub channel_id: StringView,
    pub invitee_account_id: StringView,
    pub request_id: StringView,
    pub server_extension: StringView,
    pub offline_enabled: u8,
    pub push_config: *const SignallingPushConfig,
}
#[repr(C)]
pub struct SignallingRejectInviteParams {
    pub channel_id: StringView,
    pub inviter_account_id: StringView,
    pub request_id: StringView,
    pub server_extension: StringView,
    pub offline_enabled: u8,
}
#[repr(C)]
pub struct SignallingAcceptInviteParams {
    pub channel_id: StringView,
    pub inviter_account_id: StringView,
    pub request_id: StringView,
    pub server_extension: StringView,
    pub offline_enabled: u8,
}
#[repr(C)]
pub struct SignallingEvent {
    pub event_type: i32,
    pub channel_info: SignallingChannelInfo,
    pub operator_account_id: StringView,
    pub server_extension: StringView,
    pub time: u64,
    pub invitee_account_id: StringView,
    pub inviter_account_id: StringView,
    pub request_id: StringView,
    pub push_config: *const SignallingPushConfig,
    pub unread_enabled: u8,
    pub member: *const SignallingMember,
}
#[repr(C)]
pub struct SignallingEventList {
    pub data: *const SignallingEvent,
    pub len: usize,
}
#[repr(C)]
pub struct SignallingRoomInfoList {
    pub data: *const SignallingRoomInfo,
    pub len: usize,
}

#[repr(C)]
pub struct SignallingListenerHandle {
    _private: [u8; 0],
}

#[repr(C)]
pub struct SignallingListener {
    pub has_listener: Option<unsafe extern "C" fn(i32, *mut std::ffi::c_void) -> u8>,
    pub on_online_event:
        Option<unsafe extern "C" fn(crate::SignallingEvent, *mut std::ffi::c_void)>,
    pub on_offline_event:
        Option<unsafe extern "C" fn(crate::SignallingEventList, *mut std::ffi::c_void)>,
    pub on_multi_client_event:
        Option<unsafe extern "C" fn(crate::SignallingEvent, *mut std::ffi::c_void)>,
    pub on_sync_room_info_list:
        Option<unsafe extern "C" fn(crate::SignallingRoomInfoList, *mut std::ffi::c_void)>,
    pub release: Option<unsafe extern "C" fn(*mut std::ffi::c_void)>,
    pub user_data: *mut std::ffi::c_void,
}
