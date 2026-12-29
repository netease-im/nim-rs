use crate::{LoginOption, StringView};
use std::ffi::c_void;

bridge_api! {
    pub fn nim_auth_service_add_login_listener(
        listener: *const crate::LoginListener,
        handle: *mut *mut crate::LoginListenerHandle,
    ) -> crate::Error;
    pub fn nim_auth_service_remove_login_listener(
        handle: *const crate::LoginListenerHandle,
    ) -> crate::Error;
    pub fn nim_auth_service_release_login_listener(handle: *mut crate::LoginListenerHandle);
    pub fn nim_auth_service_add_login_detail_listener(
        listener: *const crate::LoginDetailListener,
        handle: *mut *mut crate::LoginDetailListenerHandle,
    ) -> crate::Error;
    pub fn nim_auth_service_remove_login_detail_listener(
        handle: *const crate::LoginDetailListenerHandle,
    ) -> crate::Error;
    pub fn nim_auth_service_release_login_detail_listener(
        handle: *mut crate::LoginDetailListenerHandle,
    );
    pub fn nim_auth_service_login(
        account_id: StringView,
        token: StringView,
        option: *const LoginOption,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_auth_service_logout(
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_auth_service_kick_offline(
        client_id: StringView,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_auth_service_get_chatroom_link_address(
        room_id: StringView,
        success: Option<unsafe extern "C" fn(crate::StringList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_auth_service_get_login_status(status: *mut i32) -> crate::Error;
    pub fn nim_auth_service_get_connect_status(status: *mut i32) -> crate::Error;
    pub fn nim_auth_service_get_login_user(
        callback: Option<unsafe extern "C" fn(StringView, *mut c_void)>,
        user_data: *mut c_void,
    ) -> crate::Error;
    pub fn nim_auth_service_get_login_clients(
        callback: Option<unsafe extern "C" fn(*const crate::LoginClient, *mut c_void)>,
        user_data: *mut c_void,
    ) -> crate::Error;
    pub fn nim_auth_service_get_current_login_client(
        callback: Option<unsafe extern "C" fn(*const crate::LoginClient, *mut c_void)>,
        user_data: *mut c_void,
    ) -> crate::Error;
    pub fn nim_auth_service_get_kicked_offline_detail(
        callback: Option<unsafe extern "C" fn(*const crate::KickedOfflineDetail, *mut c_void)>,
        user_data: *mut c_void,
    ) -> crate::Error;
    pub fn nim_auth_service_get_data_sync(
        callback: Option<unsafe extern "C" fn(crate::DataSyncDetail, *mut c_void)>,
        user_data: *mut c_void,
    ) -> crate::Error;
    pub fn nim_auth_service_set_reconnect_delay_provider(
        provider: Option<unsafe extern "C" fn(u32, *mut c_void) -> u32>,
        release: Option<unsafe extern "C" fn(*mut c_void)>,
        user_data: *mut c_void,
    ) -> crate::Error;
}
