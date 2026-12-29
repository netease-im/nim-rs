use crate::*;
use std::ffi::c_void;
bridge_api! {
    pub fn nim_friend_service_add_friend_listener(
        listener: *const crate::FriendListener,
        handle: *mut *mut crate::FriendListenerHandle,
    ) -> crate::Error;
    pub fn nim_friend_service_remove_friend_listener(
        handle: *const crate::FriendListenerHandle,
    ) -> crate::Error;
    pub fn nim_friend_service_release_friend_listener(handle: *mut crate::FriendListenerHandle);
    pub fn nim_friend_service_add_friend(
        account_id: StringView,
        params: *const FriendAddParams,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_friend_service_delete_friend(
        account_id: StringView,
        params: *const FriendDeleteParams,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_friend_service_accept_add_application(
        application: *const FriendAddApplication,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_friend_service_reject_add_application(
        application: *const FriendAddApplication,
        postscript: StringView,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_friend_service_set_friend_info(
        account_id: StringView,
        params: *const FriendSetParams,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_friend_service_get_friend_list(
        success: Option<unsafe extern "C" fn(*const crate::FriendList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_friend_service_get_friend_by_ids(
        account_ids: StringList,
        success: Option<unsafe extern "C" fn(*const crate::FriendList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_friend_service_check_friend(
        account_ids: StringList,
        success: Option<unsafe extern "C" fn(*const crate::StringBoolMap, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_friend_service_get_add_application_list(
        option: *const FriendAddApplicationQueryOption,
        success: Option<
            unsafe extern "C" fn(*const crate::FriendAddApplicationResult, *mut c_void),
        >,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_friend_service_get_add_application_unread_count(
        success: Option<unsafe extern "C" fn(u32, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_friend_service_set_add_application_read(
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_friend_service_set_add_application_read_ex(
        application: *const FriendAddApplication,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_friend_service_search_friend_by_option(
        option: *const FriendSearchOption,
        success: Option<unsafe extern "C" fn(*const crate::FriendList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_friend_service_clear_all_add_application(
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_friend_service_clear_all_add_application_ex(
        option: *const FriendClearAddApplicationOption,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_friend_service_delete_add_application(
        application: *const FriendAddApplication,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
}
