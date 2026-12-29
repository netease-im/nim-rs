use crate::*;
use std::ffi::c_void;
bridge_api! {
    pub fn nim_user_service_add_user_listener(
        listener: *const crate::UserListener,
        handle: *mut *mut crate::UserListenerHandle,
    ) -> crate::Error;
    pub fn nim_user_service_remove_user_listener(
        handle: *const crate::UserListenerHandle,
    ) -> crate::Error;
    pub fn nim_user_service_release_user_listener(handle: *mut crate::UserListenerHandle);
    pub fn nim_user_service_get_user_list(
        account_ids: StringList,
        success: Option<unsafe extern "C" fn(*const crate::UserList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_user_service_update_self_user_profile(
        update_params: *const UserUpdateParams,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_user_service_add_user_to_block_list(
        account_id: StringView,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_user_service_remove_user_from_block_list(
        account_id: StringView,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_user_service_get_block_list(
        success: Option<unsafe extern "C" fn(crate::StringList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_user_service_get_user_list_from_cloud(
        account_ids: StringList,
        success: Option<unsafe extern "C" fn(*const crate::UserList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_user_service_search_user_by_option(
        option: *const UserSearchOption,
        success: Option<unsafe extern "C" fn(*const crate::UserList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_user_service_check_block(
        account_ids: StringList,
        success: Option<unsafe extern "C" fn(*const crate::StringBoolMap, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
}
