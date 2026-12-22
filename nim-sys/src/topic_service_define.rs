use crate::*;

pub mod topic_event {
    pub const TOPIC_ADDED: i32 = 1;
    pub const TOPICS_REMOVED: i32 = 2;
    pub const TOPIC_UPDATED: i32 = 3;
}

#[repr(C)]
pub struct Topic {
    pub topic_id: StringView,
    pub conversation_id: StringView,
    pub topic_name: StringView,
    pub server_extension: StringView,
    pub client_extension: StringView,
    pub create_time: u64,
    pub update_time: u64,
    pub message_client_id: StringView,
    pub message_server_id: StringView,
    pub message_time: u64,
}
#[repr(C)]
pub struct TopicList {
    pub data: *const Topic,
    pub len: usize,
}
#[repr(C)]
pub struct RemoveTopicsParams {
    pub topic_list: TopicList,
}
#[repr(C)]
pub struct UpdateTopicParams {
    pub topic: Topic,
    pub topic_name: StringView,
    pub server_extension: StringView,
}
#[repr(C)]
pub struct CreateTopicParams {
    pub topic_name: StringView,
    pub server_extension: StringView,
    pub client_extension: StringView,
}
#[repr(C)]
pub struct SendTopicMessageParams {
    pub send_message_params: SendMessageParams,
    pub create_topic_params: *const CreateTopicParams,
}
#[repr(C)]
pub struct TopicListOption {
    pub conversation_id: StringView,
    pub begin_time: u64,
    pub end_time: u64,
    pub next_token: StringView,
    pub anchor_time: u64,
    pub limit: u32,
    pub direction: i32,
}
#[repr(C)]
pub struct TopicListResult {
    pub topic_list: TopicList,
    pub next_token: StringView,
    pub has_more: u8,
    pub anchor_time: u64,
}
#[repr(C)]
pub struct TopicMessageListOption {
    pub topic: Topic,
    pub begin_time: u64,
    pub end_time: u64,
    pub anchor_message: *const Message,
    pub limit: u32,
    pub direction: i32,
    pub sort_order: i32,
}
#[repr(C)]
pub struct TopicMessageListResult {
    pub reply_list: MessageList,
    pub has_more: u8,
    pub anchor_message: *const Message,
}
#[repr(C)]
pub struct TopicReferList {
    pub data: *const TopicRefer,
    pub len: usize,
}

#[repr(C)]
pub struct TopicListenerHandle {
    _private: [u8; 0],
}

#[repr(C)]
pub struct TopicListener {
    pub has_listener: Option<unsafe extern "C" fn(i32, *mut std::ffi::c_void) -> u8>,
    pub on_topic_added: Option<unsafe extern "C" fn(crate::Topic, *mut std::ffi::c_void)>,
    pub on_topics_removed:
        Option<unsafe extern "C" fn(crate::TopicReferList, *mut std::ffi::c_void)>,
    pub on_topic_updated: Option<unsafe extern "C" fn(crate::Topic, *mut std::ffi::c_void)>,
    pub release: Option<unsafe extern "C" fn(*mut std::ffi::c_void)>,
    pub user_data: *mut std::ffi::c_void,
}
