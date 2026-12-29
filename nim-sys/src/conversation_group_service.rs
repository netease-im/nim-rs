use crate::*;
use std::ffi::c_void;
bridge_api! {
    pub fn nim_conversation_group_service_add_conversation_group_listener(
        listener: *const crate::ConversationGroupListener,
        handle: *mut *mut crate::ConversationGroupListenerHandle,
    ) -> crate::Error;
    pub fn nim_conversation_group_service_remove_conversation_group_listener(
        handle: *const crate::ConversationGroupListenerHandle,
    ) -> crate::Error;
    pub fn nim_conversation_group_service_release_conversation_group_listener(
        handle: *mut crate::ConversationGroupListenerHandle,
    );
    pub fn nim_conversation_group_service_create_conversation_group(
        name: StringView,
        server_extension: StringView,
        conversation_ids: StringList,
        success: Option<unsafe extern "C" fn(*const crate::ConversationGroupResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_conversation_group_service_delete_conversation_group(
        group_id: StringView,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_conversation_group_service_update_conversation_group(
        group_id: StringView,
        name: StringView,
        server_extension: StringView,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_conversation_group_service_add_conversations_to_group(
        group_id: StringView,
        conversation_ids: StringList,
        success: Option<
            unsafe extern "C" fn(*const crate::ConversationOperationResultList, *mut c_void),
        >,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_conversation_group_service_remove_conversations_from_group(
        group_id: StringView,
        conversation_ids: StringList,
        success: Option<
            unsafe extern "C" fn(*const crate::ConversationOperationResultList, *mut c_void),
        >,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_conversation_group_service_get_conversation_group(
        group_id: StringView,
        success: Option<unsafe extern "C" fn(*const crate::ConversationGroup, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_conversation_group_service_get_conversation_group_list(
        success: Option<unsafe extern "C" fn(*const crate::ConversationGroupList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_conversation_group_service_get_conversation_group_list_by_ids(
        group_ids: StringList,
        success: Option<unsafe extern "C" fn(*const crate::ConversationGroupList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
}
