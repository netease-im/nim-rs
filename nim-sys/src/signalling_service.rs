use crate::*;
use std::ffi::c_void;
bridge_api! {
    pub fn nim_signalling_service_add_signalling_listener(
        listener: *const crate::SignallingListener,
        handle: *mut *mut crate::SignallingListenerHandle,
    ) -> crate::Error;
    pub fn nim_signalling_service_remove_signalling_listener(
        handle: *const crate::SignallingListenerHandle,
    ) -> crate::Error;
    pub fn nim_signalling_service_release_signalling_listener(
        handle: *mut crate::SignallingListenerHandle,
    );
    pub fn nim_signalling_service_call(
        params: *const SignallingCallParams,
        success: Option<unsafe extern "C" fn(*const crate::SignallingCallResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_signalling_service_call_setup(
        params: *const SignallingCallSetupParams,
        success: Option<unsafe extern "C" fn(*const crate::SignallingCallSetupResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_signalling_service_create_room(
        channel_type: i32,
        channel_name: StringView,
        channel_extension: StringView,
        success: Option<unsafe extern "C" fn(*const crate::SignallingChannelInfo, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_signalling_service_close_room(
        channel_id: StringView,
        offline_enabled: u8,
        server_extension: StringView,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_signalling_service_join_room(
        params: *const SignallingJoinParams,
        success: Option<unsafe extern "C" fn(*const crate::SignallingJoinResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_signalling_service_leave_room(
        channel_id: StringView,
        offline_enabled: u8,
        server_extension: StringView,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_signalling_service_invite(
        params: *const SignallingInviteParams,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_signalling_service_cancel_invite(
        params: *const SignallingCancelInviteParams,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_signalling_service_reject_invite(
        params: *const SignallingRejectInviteParams,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_signalling_service_accept_invite(
        params: *const SignallingAcceptInviteParams,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_signalling_service_send_control(
        channel_id: StringView,
        receiver_account_id: StringView,
        server_extension: StringView,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_signalling_service_get_room_info_by_channel_name(
        channel_name: StringView,
        success: Option<unsafe extern "C" fn(*const crate::SignallingRoomInfo, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
}
