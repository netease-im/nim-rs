use crate::*;

pub mod local_conversation_event {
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
pub struct LocalConversation {
    pub conversation_id: StringView,
    pub r#type: i32,
    pub name: StringView,
    pub avatar: StringView,
    pub mute: u8,
    pub stick_top: u8,
    pub local_extension: StringView,
    pub last_message: *const LastMessage,
    pub unread_count: u32,
    pub sort_order: u64,
    pub create_time: u64,
    pub update_time: u64,
}
#[repr(C)]
pub struct LocalConversationList {
    pub data: *const LocalConversation,
    pub len: usize,
}
#[repr(C)]
pub struct LocalConversationResult {
    pub offset: u32,
    pub finished: u8,
    pub conversation_list: LocalConversationList,
}
#[repr(C)]
pub struct LocalConversationOption {
    pub conversation_types: ConversationTypeList,
    pub only_unread: u8,
}
#[repr(C)]
pub struct LocalConversationFilter {
    pub conversation_types: ConversationTypeList,
    pub ignore_muted: u8,
}

#[repr(C)]
pub struct LocalConversationListenerHandle {
    _private: [u8; 0],
}

#[repr(C)]
pub struct LocalConversationListener {
    pub has_listener: Option<unsafe extern "C" fn(i32, *mut std::ffi::c_void) -> u8>,
    pub on_sync_started: Option<unsafe extern "C" fn(*mut std::ffi::c_void)>,
    pub on_sync_finished: Option<unsafe extern "C" fn(*mut std::ffi::c_void)>,
    pub on_sync_failed: Option<unsafe extern "C" fn(crate::Error, *mut std::ffi::c_void)>,
    pub on_conversation_created:
        Option<unsafe extern "C" fn(crate::LocalConversation, *mut std::ffi::c_void)>,
    pub on_conversation_deleted:
        Option<unsafe extern "C" fn(crate::StringList, *mut std::ffi::c_void)>,
    pub on_conversation_changed:
        Option<unsafe extern "C" fn(crate::LocalConversationList, *mut std::ffi::c_void)>,
    pub on_total_unread_count_changed: Option<unsafe extern "C" fn(u32, *mut std::ffi::c_void)>,
    pub on_unread_count_changed_by_filter:
        Option<unsafe extern "C" fn(crate::LocalConversationFilter, u32, *mut std::ffi::c_void)>,
    pub on_conversation_read_time_updated:
        Option<unsafe extern "C" fn(crate::StringView, i64, *mut std::ffi::c_void)>,
    pub release: Option<unsafe extern "C" fn(*mut std::ffi::c_void)>,
    pub user_data: *mut std::ffi::c_void,
}
