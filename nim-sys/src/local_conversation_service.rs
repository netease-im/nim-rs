use crate::*;
use std::ffi::c_void;
bridge_api! {
    pub fn nim_local_conversation_service_add_conversation_listener(
        listener: *const crate::LocalConversationListener,
        handle: *mut *mut crate::LocalConversationListenerHandle,
    ) -> crate::Error;
    pub fn nim_local_conversation_service_remove_conversation_listener(
        handle: *const crate::LocalConversationListenerHandle,
    ) -> crate::Error;
    pub fn nim_local_conversation_service_release_conversation_listener(
        handle: *mut crate::LocalConversationListenerHandle,
    );
    pub fn nim_local_conversation_service_get_conversation_list(
        offset: u32,
        limit: u32,
        success: Option<unsafe extern "C" fn(*const crate::LocalConversationResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_local_conversation_service_get_conversation_list_by_option(
        offset: u32,
        limit: u32,
        option: *const LocalConversationOption,
        success: Option<unsafe extern "C" fn(*const crate::LocalConversationResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_local_conversation_service_get_conversation(
        conversation_id: StringView,
        success: Option<unsafe extern "C" fn(*const crate::LocalConversation, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_local_conversation_service_get_conversation_list_by_ids(
        conversation_ids: StringList,
        success: Option<unsafe extern "C" fn(*const crate::LocalConversationList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_local_conversation_service_create_conversation(
        conversation_id: StringView,
        success: Option<unsafe extern "C" fn(*const crate::LocalConversation, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_local_conversation_service_delete_conversation(
        conversation_id: StringView,
        clear_message: u8,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_local_conversation_service_delete_conversation_list_by_ids(
        conversation_ids: StringList,
        clear_message: u8,
        success: Option<
            unsafe extern "C" fn(*const crate::ConversationOperationResultList, *mut c_void),
        >,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_local_conversation_service_stick_top_conversation(
        conversation_id: StringView,
        stick_top: u8,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_local_conversation_service_update_conversation_local_extension(
        conversation_id: StringView,
        local_extension: StringView,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_local_conversation_service_get_total_unread_count(result: *mut u32) -> crate::Error;
    pub fn nim_local_conversation_service_get_unread_count_by_ids(
        conversation_ids: StringList,
        success: Option<unsafe extern "C" fn(u32, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_local_conversation_service_get_unread_count_by_filter(
        filter: *const LocalConversationFilter,
        success: Option<unsafe extern "C" fn(u32, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_local_conversation_service_clear_total_unread_count(
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_local_conversation_service_clear_unread_count_by_ids(
        conversation_ids: StringList,
        success: Option<
            unsafe extern "C" fn(*const crate::ConversationOperationResultList, *mut c_void),
        >,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_local_conversation_service_clear_unread_count_by_types(
        conversation_types: ConversationTypeList,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_local_conversation_service_subscribe_unread_count_by_filter(
        filter: *const LocalConversationFilter,
    ) -> crate::Error;
    pub fn nim_local_conversation_service_unsubscribe_unread_count_by_filter(
        filter: *const LocalConversationFilter,
    ) -> crate::Error;
    pub fn nim_local_conversation_service_get_conversation_read_time(
        conversation_id: StringView,
        success: Option<unsafe extern "C" fn(i64, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_local_conversation_service_mark_conversation_read(
        conversation_id: StringView,
        success: Option<unsafe extern "C" fn(i64, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_local_conversation_service_set_current_conversation(
        conversation_id: StringView,
    ) -> crate::Error;
    pub fn nim_local_conversation_service_get_stick_top_conversation_list(
        success: Option<unsafe extern "C" fn(*const crate::LocalConversationList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
}
