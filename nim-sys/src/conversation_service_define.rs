use crate::*;

pub mod conversation_event {
    pub const SYNC_STARTED: i32 = 1;
    pub const SYNC_FINISHED: i32 = 2;
    pub const SYNC_FAILED: i32 = 3;
    pub const CONVERSATION_CREATED: i32 = 4;
    pub const CONVERSATION_DELETED: i32 = 5;
    pub const CONVERSATION_CHANGED: i32 = 6;
    pub const TOTAL_UNREAD_COUNT_CHANGED: i32 = 7;
    pub const UNREAD_COUNT_CHANGED_BY_FILTER: i32 = 8;
    pub const CONVERSATION_READ_TIME_UPDATED: i32 = 9;
}

#[repr(C)]
pub struct ConversationUpdate {
    pub server_extension: StringView,
}
#[repr(C)]
pub struct ConversationResult {
    pub offset: u64,
    pub finished: u8,
    pub conversation_list: ConversationList,
}
#[repr(C)]
pub struct ConversationOption {
    pub conversation_types: ConversationTypeList,
    pub conversation_group_ids: *const StringList,
    pub only_unread: u8,
}
#[repr(C)]
pub struct ConversationTypeSet {
    pub data: *const i32,
    pub len: usize,
}
#[repr(C)]
pub struct ConversationFilter {
    pub conversation_types: ConversationTypeSet,
    pub conversation_group_id: StringView,
    pub ignore_muted: u8,
}

#[repr(C)]
pub struct ConversationListenerHandle {
    _private: [u8; 0],
}

#[repr(C)]
pub struct ConversationListener {
    pub has_listener: Option<unsafe extern "C" fn(i32, *mut std::ffi::c_void) -> u8>,
    pub on_sync_started: Option<unsafe extern "C" fn(*mut std::ffi::c_void)>,
    pub on_sync_finished: Option<unsafe extern "C" fn(*mut std::ffi::c_void)>,
    pub on_sync_failed: Option<unsafe extern "C" fn(crate::Error, *mut std::ffi::c_void)>,
    pub on_conversation_created:
        Option<unsafe extern "C" fn(crate::Conversation, *mut std::ffi::c_void)>,
    pub on_conversation_deleted:
        Option<unsafe extern "C" fn(crate::StringList, *mut std::ffi::c_void)>,
    pub on_conversation_changed:
        Option<unsafe extern "C" fn(crate::ConversationList, *mut std::ffi::c_void)>,
    pub on_total_unread_count_changed: Option<unsafe extern "C" fn(u32, *mut std::ffi::c_void)>,
    pub on_unread_count_changed_by_filter:
        Option<unsafe extern "C" fn(crate::ConversationFilter, u32, *mut std::ffi::c_void)>,
    pub on_conversation_read_time_updated:
        Option<unsafe extern "C" fn(crate::StringView, i64, *mut std::ffi::c_void)>,
    pub release: Option<unsafe extern "C" fn(*mut std::ffi::c_void)>,
    pub user_data: *mut std::ffi::c_void,
}
