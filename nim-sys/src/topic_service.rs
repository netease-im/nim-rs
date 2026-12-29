use crate::*;
use std::ffi::c_void;
bridge_api! {
    pub fn nim_topic_service_add_topic_listener(
        listener: *const crate::TopicListener,
        handle: *mut *mut crate::TopicListenerHandle,
    ) -> crate::Error;
    pub fn nim_topic_service_remove_topic_listener(
        handle: *const crate::TopicListenerHandle,
    ) -> crate::Error;
    pub fn nim_topic_service_release_topic_listener(handle: *mut crate::TopicListenerHandle);
    pub fn nim_topic_service_remove_topics(
        params: *const RemoveTopicsParams,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_topic_service_update_topic(
        params: *const UpdateTopicParams,
        success: Option<unsafe extern "C" fn(*const crate::Topic, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_topic_service_send_topic_message(
        message: *const Message,
        conversation_id: StringView,
        topic: *const Topic,
        params: *const SendTopicMessageParams,
        success: Option<unsafe extern "C" fn(*const crate::SendMessageResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        progress: Option<unsafe extern "C" fn(u32, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_topic_service_reply_topic_message(
        message: *const Message,
        reply_message: *const Message,
        topic: *const Topic,
        params: *const SendMessageParams,
        success: Option<unsafe extern "C" fn(*const crate::SendMessageResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        progress: Option<unsafe extern "C" fn(u32, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_topic_service_get_topic_by_refer(
        topic_refer: *const TopicRefer,
        success: Option<unsafe extern "C" fn(*const crate::Topic, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_topic_service_get_topic_list_by_option(
        option: *const TopicListOption,
        success: Option<unsafe extern "C" fn(*const crate::TopicListResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_topic_service_get_topic_message_list(
        option: *const TopicMessageListOption,
        success: Option<unsafe extern "C" fn(*const crate::TopicMessageListResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
}
