use crate::*;
use std::ffi::c_void;
bridge_api! {
    pub fn nim_chatroom_client_add_chatroom_client_listener(
        instance_id: u32,
        listener: *const crate::ChatroomClientListener,
        handle: *mut *mut crate::ChatroomClientListenerHandle,
    ) -> crate::Error;
    pub fn nim_chatroom_client_remove_chatroom_client_listener(
        instance_id: u32,
        handle: *const crate::ChatroomClientListenerHandle,
    ) -> crate::Error;
    pub fn nim_chatroom_client_release_chatroom_client_listener(
        handle: *mut crate::ChatroomClientListenerHandle,
    );
    pub fn nim_chatroom_client_update_app_key(
        instance_id: u32,
        app_key: StringView,
    ) -> crate::Error;
    pub fn nim_chatroom_client_enter(
        instance_id: u32,
        room_id: StringView,
        enter_params: *const ChatroomEnterParams,
        success: Option<unsafe extern "C" fn(*const crate::ChatroomEnterResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_chatroom_client_exit(instance_id: u32) -> crate::Error;
    pub fn nim_chatroom_client_get_chatroom_info(
        instance_id: u32,
        callback: Option<unsafe extern "C" fn(*const crate::ChatroomInfo, *mut c_void)>,
        user_data: *mut c_void,
    ) -> crate::Error;
}
