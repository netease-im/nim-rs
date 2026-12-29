use crate::ProxyRequest;
use std::ffi::c_void;

bridge_api! {
    pub fn nim_passthrough_service_add_passthrough_listener(
        listener: *const crate::PassthroughListener,
        handle: *mut *mut crate::PassthroughListenerHandle,
    ) -> crate::Error;
    pub fn nim_passthrough_service_remove_passthrough_listener(
        handle: *const crate::PassthroughListenerHandle,
    ) -> crate::Error;
    pub fn nim_passthrough_service_release_passthrough_listener(
        handle: *mut crate::PassthroughListenerHandle,
    );
    pub fn nim_passthrough_service_http_proxy(
        request: *const ProxyRequest,
        success: Option<unsafe extern "C" fn(*const crate::ProxyResponse, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
}
