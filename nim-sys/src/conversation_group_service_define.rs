use crate::*;

pub mod conversation_group_event {
    pub const CONVERSATION_GROUP_CREATED: i32 = 1;
    pub const CONVERSATION_GROUP_DELETED: i32 = 2;
    pub const CONVERSATION_GROUP_CHANGED: i32 = 3;
    pub const CONVERSATIONS_ADDED_TO_GROUP: i32 = 4;
    pub const CONVERSATIONS_REMOVED_FROM_GROUP: i32 = 5;
}

#[repr(C)]
pub struct ConversationGroup {
    pub group_id: StringView,
    pub name: StringView,
    pub server_extension: StringView,
    pub create_time: u64,
    pub update_time: u64,
}
#[repr(C)]
pub struct ConversationGroupResult {
    pub group: ConversationGroup,
    pub failed_list: ConversationOperationResultList,
}
#[repr(C)]
pub struct ConversationGroupList {
    pub data: *const ConversationGroup,
    pub len: usize,
}

#[repr(C)]
pub struct ConversationGroupListenerHandle {
    _private: [u8; 0],
}

#[repr(C)]
pub struct ConversationGroupListener {
    pub has_listener: Option<unsafe extern "C" fn(i32, *mut std::ffi::c_void) -> u8>,
    pub on_conversation_group_created:
        Option<unsafe extern "C" fn(crate::ConversationGroup, *mut std::ffi::c_void)>,
    pub on_conversation_group_deleted:
        Option<unsafe extern "C" fn(crate::StringView, *mut std::ffi::c_void)>,
    pub on_conversation_group_changed:
        Option<unsafe extern "C" fn(crate::ConversationGroup, *mut std::ffi::c_void)>,
    pub on_conversations_added_to_group: Option<
        unsafe extern "C" fn(crate::StringView, crate::ConversationList, *mut std::ffi::c_void),
    >,
    pub on_conversations_removed_from_group:
        Option<unsafe extern "C" fn(crate::StringView, crate::StringList, *mut std::ffi::c_void)>,
    pub release: Option<unsafe extern "C" fn(*mut std::ffi::c_void)>,
    pub user_data: *mut std::ffi::c_void,
}
