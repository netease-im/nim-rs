use crate::*;

pub mod message_event {
    pub const RECEIVE_MESSAGES: i32 = 1;
    pub const RECEIVE_P2P_MESSAGE_READ_RECEIPTS: i32 = 2;
    pub const RECEIVE_TEAM_MESSAGE_READ_RECEIPTS: i32 = 3;
    pub const MESSAGE_REVOKE_NOTIFICATIONS: i32 = 4;
    pub const MESSAGE_PIN_NOTIFICATION: i32 = 5;
    pub const MESSAGE_QUICK_COMMENT_NOTIFICATION: i32 = 6;
    pub const MESSAGE_DELETED_NOTIFICATIONS: i32 = 7;
    pub const CLEAR_HISTORY_NOTIFICATIONS: i32 = 8;
    pub const SEND_MESSAGE: i32 = 9;
    pub const RECEIVE_MESSAGES_MODIFIED: i32 = 10;
}

#[repr(C)]
pub struct ModifyMessageParams {
    pub sub_type: *const u32,
    pub text: StringView,
    pub attachment: *const MessageAttachment,
    pub server_extension: StringView,
    pub antispam_config: *const MessageAntispamConfig,
    pub route_config: *const MessageRouteConfig,
    pub push_config: *const MessagePushConfig,
    pub client_antispam_enabled: u8,
    pub client_antispam_replace: StringView,
}
#[repr(C)]
pub struct ModifyMessageResult {
    pub message: Message,
    pub error_code: i32,
    pub antispam_result: StringView,
    pub client_antispam_result: ClientAntispamResult,
}
#[repr(C)]
pub struct MessageRevokeParams {
    pub postscript: StringView,
    pub server_extension: StringView,
    pub push_content: StringView,
    pub push_payload: StringView,
    pub env: StringView,
}
#[repr(C)]
pub struct MessageListOption {
    pub message_types: MessageTypeList,
    pub conversation_id: StringView,
    pub begin_time: u64,
    pub end_time: u64,
    pub limit: u32,
    pub anchor_message: *const Message,
    pub reverse: u8,
    pub direction: i32,
    pub strict_mode: u8,
    pub only_query_local: u8,
}
#[repr(C)]
pub struct MessageListResult {
    pub messages: MessageList,
    pub anchor_message: *const Message,
    pub has_more: u8,
}
#[repr(C)]
pub struct CloudMessageListOption {
    pub conversation_id: StringView,
    pub begin_time: i64,
    pub end_time: i64,
    pub limit: u32,
    pub direction: i32,
    pub message_types: MessageTypeList,
    pub anchor_message: *const Message,
}
#[repr(C)]
pub struct MessageReferList {
    pub data: *const MessageRefer,
    pub len: usize,
}
#[repr(C)]
pub struct ThreadMessageListOption {
    pub message_refer: MessageRefer,
    pub begin_time: *const u64,
    pub end_time: *const u64,
    pub exclude_message_server_id: StringView,
    pub limit: *const u32,
    pub direction: *const i32,
}
#[repr(C)]
pub struct ThreadMessageListResult {
    pub message: Message,
    pub timestamp: u64,
    pub reply_count: u32,
    pub reply_list: MessageList,
}
#[repr(C)]
pub struct ClearHistoryMessageOption {
    pub conversation_id: StringView,
    pub delete_roam: u8,
    pub online_sync: u8,
    pub server_extension: StringView,
    pub clear_mode: i32,
}
#[repr(C)]
pub struct ClearLocalMessageParams {
    pub anchor_time: u64,
    pub delete_conversation: u8,
}
#[repr(C)]
pub struct MessageInsertParams {
    pub conversation_id: StringView,
    pub sender_id: StringView,
    pub create_time: *const u64,
    pub last_message_update_enabled: u8,
    pub unread_enabled: u8,
}
#[repr(C)]
pub struct UpdateLocalMessageParams {
    pub sub_type: *const u32,
    pub text: StringView,
    pub attachment: *const MessageAttachment,
    pub local_extension: StringView,
    pub sending_state: *const i32,
}
#[repr(C)]
pub struct TextTranslateParams {
    pub text: StringView,
    pub source_language: StringView,
    pub target_language: StringView,
}
#[repr(C)]
pub struct TextTranslationResult {
    pub translated_text: StringView,
    pub source_language: StringView,
    pub target_language: StringView,
}
#[repr(C)]
pub struct MessagePin {
    pub message_refer: MessageRefer,
    pub operator_id: StringView,
    pub server_extension: StringView,
    pub create_time: u64,
    pub update_time: u64,
}
#[repr(C)]
pub struct MessagePinList {
    pub data: *const MessagePin,
    pub len: usize,
}
#[repr(C)]
pub struct MessageQuickCommentPushConfig {
    pub need_push: u8,
    pub need_badge: u8,
    pub push_title: StringView,
    pub push_content: StringView,
    pub push_payload: StringView,
}
#[repr(C)]
pub struct MessageQuickComment {
    pub message_refer: MessageRefer,
    pub operator_id: StringView,
    pub index: u64,
    pub server_extension: StringView,
    pub create_time: *const u64,
}
#[repr(C)]
pub struct MessageQuickCommentList {
    pub data: *const MessageQuickComment,
    pub len: usize,
}
#[repr(C)]
pub struct StringMessageQuickCommentListMapPair {
    pub key: StringView,
    pub value: MessageQuickCommentList,
}
#[repr(C)]
pub struct StringMessageQuickCommentListMap {
    pub data: *const StringMessageQuickCommentListMapPair,
    pub len: usize,
}
#[repr(C)]
pub struct AddCollectionParams {
    pub collection_type: u32,
    pub collection_data: StringView,
    pub server_extension: StringView,
    pub unique_id: StringView,
}
#[repr(C)]
pub struct Collection {
    pub collection_id: StringView,
    pub collection_type: u32,
    pub collection_data: StringView,
    pub server_extension: StringView,
    pub unique_id: StringView,
    pub create_time: u64,
    pub update_time: u64,
}
#[repr(C)]
pub struct CollectionList {
    pub data: *const Collection,
    pub len: usize,
}
#[repr(C)]
pub struct CollectionOption {
    pub begin_time: u64,
    pub end_time: u64,
    pub anchor_collection: *const Collection,
    pub direction: i32,
    pub limit: u32,
    pub collection_type: u32,
}
#[repr(C)]
pub struct CollectionListResult {
    pub total_count: u32,
    pub collection_list: CollectionList,
}
#[repr(C)]
pub struct P2PMessageReadReceipt {
    pub conversation_id: StringView,
    pub timestamp: u64,
    pub action_time: u64,
}
#[repr(C)]
pub struct TeamMessageReadReceipt {
    pub conversation_id: StringView,
    pub message_server_id: StringView,
    pub message_client_id: StringView,
    pub read_count: u32,
    pub unread_count: u32,
    pub latest_read_account: StringView,
}
#[repr(C)]
pub struct TeamMessageReadReceiptList {
    pub data: *const TeamMessageReadReceipt,
    pub len: usize,
}
#[repr(C)]
pub struct StringSet {
    pub data: *const StringView,
    pub len: usize,
}
#[repr(C)]
pub struct TeamMessageReadReceiptDetail {
    pub read_receipt: TeamMessageReadReceipt,
    pub read_account_list: StringList,
    pub unread_account_list: StringList,
}
#[repr(C)]
pub struct VoiceToTextParams {
    pub voice_path: StringView,
    pub voice_url: StringView,
    pub mime_type: StringView,
    pub sample_rate: StringView,
    pub duration: u64,
    pub scene_name: StringView,
}
#[repr(C)]
pub struct Uint32TList {
    pub data: *const u32,
    pub len: usize,
}
#[repr(C)]
pub struct MessageSearchParams {
    pub keyword: StringView,
    pub begin_time: u64,
    pub end_time: u64,
    pub conversation_limit: u32,
    pub message_limit: u32,
    pub sort_order: i32,
    pub p2p_account_ids: StringList,
    pub team_ids: StringList,
    pub sender_account_ids: StringList,
    pub message_types: MessageTypeList,
    pub message_sub_types: Uint32TList,
}
#[repr(C)]
pub struct Int32TList {
    pub data: *const i32,
    pub len: usize,
}
#[repr(C)]
pub struct MessageSearchExParams {
    pub conversation_id: StringView,
    pub keyword_list: *const StringList,
    pub keyword_match_type: i32,
    pub sender_account_ids: *const StringList,
    pub message_types: *const MessageTypeList,
    pub message_subtypes: *const Int32TList,
    pub search_start_time: i64,
    pub search_time_period: i64,
    pub direction: i32,
    pub strategy: i32,
    pub limit: u32,
    pub page_token: StringView,
    pub total_count: u8,
    pub tokenizer: u8,
}
#[repr(C)]
pub struct MessageSearchItem {
    pub conversation_id: StringView,
    pub messages: MessageList,
    pub count: u32,
}
#[repr(C)]
pub struct MessageSearchItemList {
    pub data: *const MessageSearchItem,
    pub len: usize,
}
#[repr(C)]
pub struct MessageSearchResult {
    pub count: u32,
    pub items: MessageSearchItemList,
    pub next_page_token: StringView,
}
#[repr(C)]
pub struct MessageAIStreamStopParams {
    pub operation_type: i32,
    pub update_content: StringView,
}
#[repr(C)]
pub struct MessageAIRegenParams {
    pub operation_type: i32,
}
#[repr(C)]
pub struct P2PMessageReadReceiptList {
    pub data: *const P2PMessageReadReceipt,
    pub len: usize,
}
#[repr(C)]
pub struct MessageRevokeNotification {
    pub message_refer: MessageRefer,
    pub message: *const Message,
    pub server_extension: StringView,
    pub postscript: StringView,
    pub revoke_account_id: StringView,
    pub revoke_type: i32,
    pub callback_extension: StringView,
    pub notification_source: i32,
}
#[repr(C)]
pub struct MessageRevokeNotificationList {
    pub data: *const MessageRevokeNotification,
    pub len: usize,
}
#[repr(C)]
pub struct MessagePinNotification {
    pub pin_state: i32,
    pub pin: MessagePin,
}
#[repr(C)]
pub struct MessageQuickCommentNotification {
    pub operation_type: i32,
    pub quick_comment: MessageQuickComment,
}
#[repr(C)]
pub struct MessageDeletedNotification {
    pub message_refer: MessageRefer,
    pub message: *const Message,
    pub delete_time: u64,
    pub server_extension: StringView,
}
#[repr(C)]
pub struct MessageDeletedNotificationList {
    pub data: *const MessageDeletedNotification,
    pub len: usize,
}
#[repr(C)]
pub struct ClearHistoryNotification {
    pub conversation_id: StringView,
    pub delete_time: u64,
    pub server_extension: StringView,
}
#[repr(C)]
pub struct ClearHistoryNotificationList {
    pub data: *const ClearHistoryNotification,
    pub len: usize,
}

#[repr(C)]
pub struct MessageCustomAttachmentParserHandle {
    _private: [u8; 0],
}

#[repr(C)]
pub struct MessageParserResult {
    _private: [u8; 0],
}

#[repr(C)]
pub struct MessageListenerHandle {
    _private: [u8; 0],
}

#[repr(C)]
pub struct MessageListener {
    pub has_listener: Option<unsafe extern "C" fn(i32, *mut std::ffi::c_void) -> u8>,
    pub on_receive_messages:
        Option<unsafe extern "C" fn(crate::MessageList, *mut std::ffi::c_void)>,
    pub on_receive_p2p_message_read_receipts:
        Option<unsafe extern "C" fn(crate::P2PMessageReadReceiptList, *mut std::ffi::c_void)>,
    pub on_receive_team_message_read_receipts:
        Option<unsafe extern "C" fn(crate::TeamMessageReadReceiptList, *mut std::ffi::c_void)>,
    pub on_message_revoke_notifications:
        Option<unsafe extern "C" fn(crate::MessageRevokeNotificationList, *mut std::ffi::c_void)>,
    pub on_message_pin_notification:
        Option<unsafe extern "C" fn(crate::MessagePinNotification, *mut std::ffi::c_void)>,
    pub on_message_quick_comment_notification:
        Option<unsafe extern "C" fn(crate::MessageQuickCommentNotification, *mut std::ffi::c_void)>,
    pub on_message_deleted_notifications:
        Option<unsafe extern "C" fn(crate::MessageDeletedNotificationList, *mut std::ffi::c_void)>,
    pub on_clear_history_notifications:
        Option<unsafe extern "C" fn(crate::ClearHistoryNotificationList, *mut std::ffi::c_void)>,
    pub on_send_message: Option<unsafe extern "C" fn(crate::Message, *mut std::ffi::c_void)>,
    pub on_receive_messages_modified:
        Option<unsafe extern "C" fn(crate::MessageList, *mut std::ffi::c_void)>,
    pub release: Option<unsafe extern "C" fn(*mut std::ffi::c_void)>,
    pub user_data: *mut std::ffi::c_void,
}
