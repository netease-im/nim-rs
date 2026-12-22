use crate::*;
#[repr(C)]
pub struct MessageRefer {
    pub sender_id: StringView,
    pub receiver_id: StringView,
    pub message_client_id: StringView,
    pub message_server_id: StringView,
    pub conversation_type: i32,
    pub conversation_id: StringView,
    pub create_time: u64,
}
#[repr(C)]
pub struct MessageAttachment {
    pub raw: StringView,
    pub attachment_type: i32,
    pub detail: *const std::ffi::c_void,
}
#[repr(C)]
pub struct LastMessage {
    pub last_message_state: i32,
    pub message_refer: *const MessageRefer,
    pub message_type: *const i32,
    pub sub_type: *const u32,
    pub sending_state: *const i32,
    pub text: StringView,
    pub attachment: *const MessageAttachment,
    pub revoke_account_id: StringView,
    pub revoke_type: *const i32,
    pub sender_id: StringView,
    pub sender_name: StringView,
    pub server_extension: StringView,
    pub callback_extension: StringView,
}
#[repr(C)]
pub struct Conversation {
    pub conversation_id: StringView,
    pub r#type: i32,
    pub name: StringView,
    pub avatar: StringView,
    pub mute: u8,
    pub stick_top: u8,
    pub group_ids: StringList,
    pub local_extension: StringView,
    pub server_extension: StringView,
    pub last_message: *const LastMessage,
    pub unread_count: u32,
    pub sort_order: u64,
    pub create_time: u64,
    pub update_time: u64,
    pub last_read_time: u64,
}
#[repr(C)]
pub struct MessageFileAttachment {
    pub size: u64,
    pub md5: StringView,
    pub url: StringView,
    pub name: StringView,
    pub path: StringView,
    pub ext: StringView,
    pub scene_name: StringView,
    pub upload_state: i32,
}
#[repr(C)]
pub struct MessageImageAttachment {
    pub size: u64,
    pub md5: StringView,
    pub url: StringView,
    pub name: StringView,
    pub path: StringView,
    pub ext: StringView,
    pub scene_name: StringView,
    pub upload_state: i32,
    pub width: u32,
    pub height: u32,
}
#[repr(C)]
pub struct MessageAudioAttachment {
    pub size: u64,
    pub md5: StringView,
    pub url: StringView,
    pub name: StringView,
    pub path: StringView,
    pub ext: StringView,
    pub scene_name: StringView,
    pub upload_state: i32,
    pub duration: u32,
}
#[repr(C)]
pub struct MessageVideoAttachment {
    pub size: u64,
    pub md5: StringView,
    pub url: StringView,
    pub name: StringView,
    pub path: StringView,
    pub ext: StringView,
    pub scene_name: StringView,
    pub upload_state: i32,
    pub duration: u32,
    pub width: u32,
    pub height: u32,
}
#[repr(C)]
pub struct MessageLocationAttachment {
    pub latitude: f64,
    pub longitude: f64,
    pub address: StringView,
}
#[repr(C)]
pub struct MessageCallDuration {
    pub account_id: StringView,
    pub duration: u32,
}
#[repr(C)]
pub struct MessageCallDurationList {
    pub data: *const MessageCallDuration,
    pub len: usize,
}
#[repr(C)]
pub struct MessageCallAttachment {
    pub r#type: i32,
    pub channel_id: StringView,
    pub status: i32,
    pub durations: MessageCallDurationList,
}
#[repr(C)]
pub struct UpdatedTeamInfo {
    pub name: StringView,
    pub member_limit: *const u32,
    pub intro: StringView,
    pub announcement: StringView,
    pub avatar: StringView,
    pub server_extension: StringView,
    pub join_mode: *const i32,
    pub agree_mode: *const i32,
    pub invite_mode: *const i32,
    pub update_info_mode: *const i32,
    pub update_extension_mode: *const i32,
    pub chat_banned_mode: *const i32,
    pub customer_extension: StringView,
}
#[repr(C)]
pub struct MessageTeamNotificationAttachment {
    pub r#type: i32,
    pub server_extension: StringView,
    pub target_ids: StringList,
    pub chat_banned: u8,
    pub updated_team_info: *const UpdatedTeamInfo,
}
#[repr(C)]
pub struct ChatroomUpdateParams {
    pub room_name: StringView,
    pub announcement: StringView,
    pub live_url: StringView,
    pub server_extension: StringView,
    pub notification_enabled: u8,
    pub notification_extension: StringView,
    pub queue_level_mode: *const i32,
}
#[repr(C)]
pub struct ChatroomEnterInfo {
    pub room_nick: StringView,
    pub room_avatar: StringView,
    pub enter_time: u64,
    pub client_type: u32,
}
#[repr(C)]
pub struct ChatroomEnterInfoList {
    pub data: *const ChatroomEnterInfo,
    pub len: usize,
}
#[repr(C)]
pub struct ChatroomMember {
    pub room_id: StringView,
    pub account_id: StringView,
    pub member_role: i32,
    pub member_level: *const u32,
    pub room_nick: StringView,
    pub room_avatar: StringView,
    pub server_extension: StringView,
    pub is_online: u8,
    pub blocked: u8,
    pub chat_banned: u8,
    pub temp_chat_banned: u8,
    pub temp_chat_banned_duration: u64,
    pub tags: StringList,
    pub notify_target_tags: StringView,
    pub enter_time: u64,
    pub update_time: u64,
    pub valid: u8,
    pub multi_enter_info: ChatroomEnterInfoList,
}
#[repr(C)]
pub struct ChatroomNotificationAttachment {
    pub r#type: i32,
    pub target_ids: StringList,
    pub target_nicks: StringList,
    pub target_tag: StringView,
    pub operator_id: StringView,
    pub operator_nick: StringView,
    pub notification_extension: StringView,
    pub tags: StringList,
    pub chatroom_update_params: *const ChatroomUpdateParams,
    pub chatroom_member: *const ChatroomMember,
}
#[repr(C)]
pub struct ChatroomMessageRevokeNotificationAttachment {
    pub r#type: i32,
    pub target_ids: StringList,
    pub target_nicks: StringList,
    pub target_tag: StringView,
    pub operator_id: StringView,
    pub operator_nick: StringView,
    pub notification_extension: StringView,
    pub tags: StringList,
    pub chatroom_update_params: *const ChatroomUpdateParams,
    pub chatroom_member: *const ChatroomMember,
    pub message_client_id: StringView,
    pub message_time: u64,
}
#[repr(C)]
pub struct ChatroomQueueElement {
    pub key: StringView,
    pub value: StringView,
    pub account_id: StringView,
    pub nick: StringView,
    pub extension: StringView,
}
#[repr(C)]
pub struct ChatroomQueueElementList {
    pub data: *const ChatroomQueueElement,
    pub len: usize,
}
#[repr(C)]
pub struct ChatroomQueueNotificationAttachment {
    pub r#type: i32,
    pub target_ids: StringList,
    pub target_nicks: StringList,
    pub target_tag: StringView,
    pub operator_id: StringView,
    pub operator_nick: StringView,
    pub notification_extension: StringView,
    pub tags: StringList,
    pub chatroom_update_params: *const ChatroomUpdateParams,
    pub chatroom_member: *const ChatroomMember,
    pub elements: ChatroomQueueElementList,
    pub queue_change_type: i32,
}
#[repr(C)]
pub struct ChatroomChatBannedNotificationAttachment {
    pub r#type: i32,
    pub target_ids: StringList,
    pub target_nicks: StringList,
    pub target_tag: StringView,
    pub operator_id: StringView,
    pub operator_nick: StringView,
    pub notification_extension: StringView,
    pub tags: StringList,
    pub chatroom_update_params: *const ChatroomUpdateParams,
    pub chatroom_member: *const ChatroomMember,
    pub chat_banned: u8,
    pub temp_chat_banned: u8,
    pub temp_chat_banned_duration: u64,
}
#[repr(C)]
pub struct ChatroomMemberEnterNotificationAttachment {
    pub r#type: i32,
    pub target_ids: StringList,
    pub target_nicks: StringList,
    pub target_tag: StringView,
    pub operator_id: StringView,
    pub operator_nick: StringView,
    pub notification_extension: StringView,
    pub tags: StringList,
    pub chatroom_update_params: *const ChatroomUpdateParams,
    pub chatroom_member: *const ChatroomMember,
    pub chat_banned: u8,
    pub temp_chat_banned: u8,
    pub temp_chat_banned_duration: u64,
}
#[repr(C)]
pub struct ChatroomMemberRoleUpdateAttachment {
    pub r#type: i32,
    pub target_ids: StringList,
    pub target_nicks: StringList,
    pub target_tag: StringView,
    pub operator_id: StringView,
    pub operator_nick: StringView,
    pub notification_extension: StringView,
    pub tags: StringList,
    pub chatroom_update_params: *const ChatroomUpdateParams,
    pub chatroom_member: *const ChatroomMember,
    pub previous_role: i32,
    pub current_member: ChatroomMember,
}
#[repr(C)]
pub struct ConversationOperationResult {
    pub conversation_id: StringView,
    pub error: Error,
}
#[repr(C)]
pub struct ConversationOperationResultList {
    pub data: *const ConversationOperationResult,
    pub len: usize,
}
#[repr(C)]
pub struct ConversationList {
    pub data: *const Conversation,
    pub len: usize,
}
#[repr(C)]
pub struct ConversationTypeList {
    pub data: *const i32,
    pub len: usize,
}
#[repr(C)]
pub struct MessageStatus {
    pub error_code: u32,
    pub read_receipt_sent: u8,
}
#[repr(C)]
pub struct MessageConfig {
    pub read_receipt_enabled: u8,
    pub last_message_update_enabled: u8,
    pub history_enabled: u8,
    pub roaming_enabled: u8,
    pub online_sync_enabled: u8,
    pub offline_enabled: u8,
    pub unread_enabled: u8,
}
#[repr(C)]
pub struct MessagePushConfig {
    pub push_enabled: u8,
    pub push_nick_enabled: u8,
    pub push_content: StringView,
    pub push_payload: StringView,
    pub force_push: u8,
    pub force_push_content: StringView,
    pub force_push_account_ids: StringList,
}
#[repr(C)]
pub struct MessageRouteConfig {
    pub route_enabled: u8,
    pub route_environment: StringView,
}
#[repr(C)]
pub struct MessageAntispamConfig {
    pub antispam_enabled: u8,
    pub antispam_business_id: StringView,
    pub antispam_custom_message: StringView,
    pub antispam_cheating: StringView,
    pub antispam_extension: StringView,
}
#[repr(C)]
pub struct MessageRobotConfig {
    pub account_id: StringView,
    pub topic: StringView,
    pub function: StringView,
    pub custom_content: StringView,
}
#[repr(C)]
pub struct TopicRefer {
    pub conversation_id: StringView,
    pub topic_id: StringView,
    pub create_time: u64,
}
#[repr(C)]
pub struct AIRAGInfo {
    pub name: StringView,
    pub description: StringView,
    pub icon: StringView,
    pub url: StringView,
    pub title: StringView,
    pub time: i64,
}
#[repr(C)]
pub struct AIRAGInfoList {
    pub data: *const AIRAGInfo,
    pub len: usize,
}
#[repr(C)]
pub struct MessageAIStreamChunk {
    pub content: StringView,
    pub message_time: i64,
    pub chunk_time: i64,
    pub r#type: i32,
    pub index: u32,
}
#[repr(C)]
pub struct MessageAIConfig {
    pub account_id: StringView,
    pub ai_status: i32,
    pub ai_stream: u8,
    pub ai_stream_status: i32,
    pub ai_rags: *const AIRAGInfoList,
    pub ai_stream_last_chunk: *const MessageAIStreamChunk,
}
#[repr(C)]
pub struct MessageStreamChunk {
    pub content: StringView,
    pub message_time: i64,
    pub chunk_time: i64,
    pub r#type: i32,
    pub index: u32,
}
#[repr(C)]
pub struct MessageStreamConfig {
    pub status: i32,
    pub rags: *const AIRAGInfoList,
    pub last_chunk: *const MessageStreamChunk,
}
#[repr(C)]
pub struct Message {
    pub message_client_id: StringView,
    pub message_server_id: StringView,
    pub create_time: u64,
    pub sender_id: StringView,
    pub sender_name: StringView,
    pub receiver_id: StringView,
    pub conversation_type: i32,
    pub conversation_id: StringView,
    pub message_type: i32,
    pub sub_type: u32,
    pub audio_state: u32,
    pub text: StringView,
    pub attachment: *const MessageAttachment,
    pub server_extension: StringView,
    pub local_extension: StringView,
    pub callback_extension: StringView,
    pub sending_state: *const i32,
    pub attachment_upload_state: *const i32,
    pub message_status: MessageStatus,
    pub message_config: MessageConfig,
    pub push_config: MessagePushConfig,
    pub route_config: MessageRouteConfig,
    pub antispam_config: MessageAntispamConfig,
    pub robot_config: MessageRobotConfig,
    pub thread_root: *const MessageRefer,
    pub thread_reply: *const MessageRefer,
    pub topic_refer: *const TopicRefer,
    pub is_self: u8,
    pub is_deleted: u8,
    pub ai_config: *const MessageAIConfig,
    pub stream_config: *const MessageStreamConfig,
    pub modify_time: *const u64,
    pub modify_account_id: StringView,
    pub message_source: i32,
    pub from_client_type: i32,
}
#[repr(C)]
pub struct AIModelCallContent {
    pub msg: StringView,
    pub r#type: i32,
}
#[repr(C)]
pub struct AIModelCallMessage {
    pub role: i32,
    pub msg: StringView,
    pub r#type: i32,
}
#[repr(C)]
pub struct AIModelCallMessageList {
    pub data: *const AIModelCallMessage,
    pub len: usize,
}
#[repr(C)]
pub struct AIModelConfigParams {
    pub prompt: StringView,
    pub max_tokens: *const i32,
    pub top_p: *const f64,
    pub temperature: *const f64,
}
#[repr(C)]
pub struct MessageAIConfigParams {
    pub account_id: StringView,
    pub ai_stream: u8,
    pub content: *const AIModelCallContent,
    pub messages: *const AIModelCallMessageList,
    pub prompt_variables: StringView,
    pub model_config_params: *const AIModelConfigParams,
}
#[repr(C)]
pub struct MessageTargetConfig {
    pub inclusive: u8,
    pub receiver_ids: StringList,
    pub new_member_visible: u8,
}
#[repr(C)]
pub struct SendMessageParams {
    pub message_config: MessageConfig,
    pub route_config: MessageRouteConfig,
    pub push_config: MessagePushConfig,
    pub antispam_config: MessageAntispamConfig,
    pub robot_config: MessageRobotConfig,
    pub client_antispam_enabled: u8,
    pub client_antispam_replace: StringView,
    pub ai_config: *const MessageAIConfigParams,
    pub target_config: *const MessageTargetConfig,
}
#[repr(C)]
pub struct ClientAntispamResult {
    pub operate_type: i32,
    pub replaced_text: StringView,
}
#[repr(C)]
pub struct SendMessageResult {
    pub message: Message,
    pub antispam_result: StringView,
    pub client_antispam_result: *const ClientAntispamResult,
}
#[repr(C)]
pub struct MessageTypeList {
    pub data: *const i32,
    pub len: usize,
}
#[repr(C)]
pub struct MessageList {
    pub data: *const Message,
    pub len: usize,
}
#[repr(C)]
pub struct AntispamConfig {
    pub antispam_business_id: StringView,
}
#[repr(C)]
pub struct Postscript {
    pub from_account: StringView,
    pub time: u64,
    pub content: StringView,
}
#[repr(C)]
pub struct PostscriptList {
    pub data: *const Postscript,
    pub len: usize,
}
#[repr(C)]
pub struct User {
    pub account_id: StringView,
    pub name: StringView,
    pub avatar: StringView,
    pub sign: StringView,
    pub email: StringView,
    pub birthday: StringView,
    pub mobile: StringView,
    pub gender: *const u32,
    pub server_extension: StringView,
    pub create_time: u64,
    pub update_time: u64,
}
#[repr(C)]
pub struct StringBoolMapPair {
    pub key: StringView,
    pub value: u8,
}
#[repr(C)]
pub struct StringBoolMap {
    pub data: *const StringBoolMapPair,
    pub len: usize,
}
#[repr(C)]
pub struct LocationInfo {
    pub x: *const f64,
    pub y: *const f64,
    pub z: *const f64,
}
#[repr(C)]
pub struct ChatroomLocationConfig {
    pub location_info: LocationInfo,
    pub distance: *const f64,
}
#[repr(C)]
pub struct ChatroomInfo {
    pub room_id: StringView,
    pub room_name: StringView,
    pub announcement: StringView,
    pub live_url: StringView,
    pub is_valid_room: u8,
    pub server_extension: StringView,
    pub queue_level_mode: i32,
    pub creator_account_id: StringView,
    pub online_user_count: u32,
    pub chat_banned: u8,
}
