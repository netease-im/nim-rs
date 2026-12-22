use crate::*;

pub mod ai_event {
    pub const PROXY_AI_MODEL_CALL: i32 = 1;
    pub const PROXY_AI_MODEL_STREAM_CALL: i32 = 2;
}

#[repr(C)]
pub struct AIModelConfig {
    pub model: StringView,
    pub prompt: StringView,
    pub prompt_keys: *const StringList,
    pub max_tokens: *const u32,
    pub top_p: StringView,
    pub temperature: StringView,
}
#[repr(C)]
pub struct AIUser {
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
    pub model_type: i32,
    pub ai_model_type: i32,
    pub model_config: AIModelConfig,
}
#[repr(C)]
pub struct AIUserSharedPtrList {
    pub data: *const *const AIUser,
    pub len: usize,
}
#[repr(C)]
pub struct ProxyAICallAntispamConfig {
    pub antispam_enabled: u8,
    pub antispam_business_id: StringView,
}
#[repr(C)]
pub struct ProxyAIModelCallParams {
    pub account_id: StringView,
    pub request_id: StringView,
    pub content: AIModelCallContent,
    pub messages: *const AIModelCallMessageList,
    pub prompt_variables: StringView,
    pub model_config_params: *const AIModelConfigParams,
    pub antispam_config: *const ProxyAICallAntispamConfig,
    pub ai_stream: u8,
}
#[repr(C)]
pub struct AIModelStreamCallStopParams {
    pub account_id: StringView,
    pub request_id: StringView,
}
#[repr(C)]
pub struct CreateUserAIBotParams {
    pub account_id: StringView,
    pub name: StringView,
    pub avatar: StringView,
    pub sign: StringView,
    pub server_extension: StringView,
}
#[repr(C)]
pub struct CreateUserAIBotResult {
    pub token: StringView,
}
#[repr(C)]
pub struct GetUserAIBotListParams {
    pub page_token: StringView,
    pub limit: *const u32,
}
#[repr(C)]
pub struct UserAIBot {
    pub account_id: StringView,
    pub name: StringView,
    pub avatar: StringView,
    pub sign: StringView,
    pub gender: *const i32,
    pub email: StringView,
    pub birthday: StringView,
    pub mobile: StringView,
    pub server_extension: StringView,
    pub r#type: *const i32,
    pub valid_flag: *const i32,
    pub create_time: *const u64,
    pub update_time: *const u64,
    pub owner_id: StringView,
    pub token: StringView,
}
#[repr(C)]
pub struct UserAIBotList {
    pub data: *const UserAIBot,
    pub len: usize,
}
#[repr(C)]
pub struct GetUserAIBotListResult {
    pub bots: UserAIBotList,
    pub has_more: u8,
    pub next_token: StringView,
}
#[repr(C)]
pub struct GetUserAIBotParams {
    pub account_id: StringView,
}
#[repr(C)]
pub struct UpdateUserAIBotParams {
    pub account_id: StringView,
    pub name: StringView,
    pub avatar: StringView,
    pub sign: StringView,
    pub server_extension: StringView,
}
#[repr(C)]
pub struct DeleteUserAIBotParams {
    pub account_id: StringView,
}
#[repr(C)]
pub struct RefreshUserAIBotTokenParams {
    pub account_id: StringView,
}
#[repr(C)]
pub struct RefreshUserAIBotTokenResult {
    pub token: StringView,
}
#[repr(C)]
pub struct BindUserAIBotToQrCodeParams {
    pub account_id: StringView,
    pub token: StringView,
    pub qr_code: StringView,
}
#[repr(C)]
pub struct AIModelCallResult {
    pub code: u32,
    pub account_id: StringView,
    pub request_id: StringView,
    pub content: *const AIModelCallContent,
    pub ai_rags: *const AIRAGInfoList,
    pub timestamp: i64,
    pub ai_stream: u8,
    pub ai_stream_status: i32,
}
#[repr(C)]
pub struct AIModelStreamCallChunk {
    pub content: StringView,
    pub chunk_time: i64,
    pub r#type: i32,
    pub index: u32,
}
#[repr(C)]
pub struct AIModelStreamCallContent {
    pub msg: StringView,
    pub r#type: i32,
    pub last_chunk: AIModelStreamCallChunk,
}
#[repr(C)]
pub struct AIModelStreamCallResult {
    pub code: i32,
    pub account_id: StringView,
    pub request_id: StringView,
    pub content: *const AIModelStreamCallContent,
    pub ai_rags: *const AIRAGInfoList,
    pub timestamp: i64,
}

#[repr(C)]
pub struct AIListenerHandle {
    _private: [u8; 0],
}

#[repr(C)]
pub struct AIListener {
    pub has_listener: Option<unsafe extern "C" fn(i32, *mut std::ffi::c_void) -> u8>,
    pub on_proxy_ai_model_call:
        Option<unsafe extern "C" fn(crate::AIModelCallResult, *mut std::ffi::c_void)>,
    pub on_proxy_ai_model_stream_call:
        Option<unsafe extern "C" fn(crate::AIModelStreamCallResult, *mut std::ffi::c_void)>,
    pub release: Option<unsafe extern "C" fn(*mut std::ffi::c_void)>,
    pub user_data: *mut std::ffi::c_void,
}
