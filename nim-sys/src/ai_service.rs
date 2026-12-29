use crate::*;
use std::ffi::c_void;
bridge_api! {
    pub fn nim_ai_service_add_ai_listener(
        listener: *const crate::AIListener,
        handle: *mut *mut crate::AIListenerHandle,
    ) -> crate::Error;
    pub fn nim_ai_service_remove_ai_listener(
        handle: *const crate::AIListenerHandle,
    ) -> crate::Error;
    pub fn nim_ai_service_release_ai_listener(handle: *mut crate::AIListenerHandle);
    pub fn nim_ai_service_get_ai_user_list(
        success: Option<unsafe extern "C" fn(*const crate::AIUserSharedPtrList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_ai_service_proxy_ai_model_call(
        params: *const ProxyAIModelCallParams,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_ai_service_stop_ai_model_stream_call(
        params: *const AIModelStreamCallStopParams,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_ai_service_create_user_ai_bot(
        params: *const CreateUserAIBotParams,
        success: Option<unsafe extern "C" fn(*const crate::CreateUserAIBotResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_ai_service_get_user_ai_bot_list(
        params: *const GetUserAIBotListParams,
        success: Option<unsafe extern "C" fn(*const crate::GetUserAIBotListResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_ai_service_get_user_ai_bot(
        params: *const GetUserAIBotParams,
        success: Option<unsafe extern "C" fn(*const crate::UserAIBot, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_ai_service_update_user_ai_bot(
        params: *const UpdateUserAIBotParams,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_ai_service_delete_user_ai_bot(
        params: *const DeleteUserAIBotParams,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_ai_service_refresh_user_ai_bot_token(
        params: *const RefreshUserAIBotTokenParams,
        success: Option<
            unsafe extern "C" fn(*const crate::RefreshUserAIBotTokenResult, *mut c_void),
        >,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_ai_service_bind_user_ai_bot_to_qr_code(
        params: *const BindUserAIBotToQrCodeParams,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
}
