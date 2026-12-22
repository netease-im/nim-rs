use crate::*;

pub mod chatroom_queue_event {
    pub const CHATROOM_QUEUE_OFFERED: i32 = 1;
    pub const CHATROOM_QUEUE_POLLED: i32 = 2;
    pub const CHATROOM_QUEUE_DROPPED: i32 = 3;
    pub const CHATROOM_QUEUE_PART_CLEARED: i32 = 4;
    pub const CHATROOM_QUEUE_BATCH_UPDATED: i32 = 5;
    pub const CHATROOM_QUEUE_BATCH_OFFERED: i32 = 6;
}

#[repr(C)]
pub struct ChatroomQueueOfferParams {
    pub element_key: StringView,
    pub element_value: StringView,
    pub transient: u8,
    pub element_owner_account_id: StringView,
}

#[repr(C)]
pub struct ChatroomQueueListenerHandle {
    _private: [u8; 0],
}

#[repr(C)]
pub struct ChatroomQueueListener {
    pub has_listener: Option<unsafe extern "C" fn(i32, *mut std::ffi::c_void) -> u8>,
    pub on_chatroom_queue_offered:
        Option<unsafe extern "C" fn(crate::ChatroomQueueElement, *mut std::ffi::c_void)>,
    pub on_chatroom_queue_polled:
        Option<unsafe extern "C" fn(crate::ChatroomQueueElement, *mut std::ffi::c_void)>,
    pub on_chatroom_queue_dropped: Option<unsafe extern "C" fn(*mut std::ffi::c_void)>,
    pub on_chatroom_queue_part_cleared:
        Option<unsafe extern "C" fn(crate::ChatroomQueueElementList, *mut std::ffi::c_void)>,
    pub on_chatroom_queue_batch_updated:
        Option<unsafe extern "C" fn(crate::ChatroomQueueElementList, *mut std::ffi::c_void)>,
    pub on_chatroom_queue_batch_offered:
        Option<unsafe extern "C" fn(crate::ChatroomQueueElementList, *mut std::ffi::c_void)>,
    pub release: Option<unsafe extern "C" fn(*mut std::ffi::c_void)>,
    pub user_data: *mut std::ffi::c_void,
}
