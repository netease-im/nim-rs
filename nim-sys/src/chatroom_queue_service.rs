use crate::*;
use std::ffi::c_void;
bridge_api! {
    pub fn nim_chatroom_queue_service_add_queue_listener(
        instance_id: u32,
        listener: *const crate::ChatroomQueueListener,
        handle: *mut *mut crate::ChatroomQueueListenerHandle,
    ) -> crate::Error;
    pub fn nim_chatroom_queue_service_remove_queue_listener(
        instance_id: u32,
        handle: *const crate::ChatroomQueueListenerHandle,
    ) -> crate::Error;
    pub fn nim_chatroom_queue_service_release_queue_listener(
        handle: *mut crate::ChatroomQueueListenerHandle,
    );
    pub fn nim_chatroom_queue_service_queue_init(
        instance_id: u32,
        size: u32,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_chatroom_queue_service_queue_drop(
        instance_id: u32,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_chatroom_queue_service_queue_offer(
        instance_id: u32,
        params: *const ChatroomQueueOfferParams,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_chatroom_queue_service_queue_poll(
        instance_id: u32,
        element_key: StringView,
        success: Option<unsafe extern "C" fn(*const crate::ChatroomQueueElement, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_chatroom_queue_service_queue_peek(
        instance_id: u32,
        success: Option<unsafe extern "C" fn(*const crate::ChatroomQueueElement, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_chatroom_queue_service_queue_list(
        instance_id: u32,
        success: Option<unsafe extern "C" fn(*const crate::ChatroomQueueElementList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_chatroom_queue_service_queue_batch_update(
        instance_id: u32,
        elements: ChatroomQueueElementList,
        notification_enabled: u8,
        notification_extension: StringView,
        success: Option<unsafe extern "C" fn(crate::StringList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
}
