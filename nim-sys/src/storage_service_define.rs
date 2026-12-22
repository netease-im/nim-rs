use crate::*;
#[repr(C)]
pub struct UploadFileParams {
    pub file_path: StringView,
    pub scene_name: StringView,
}
#[repr(C)]
pub struct UploadFileTask {
    pub task_id: StringView,
    pub upload_params: UploadFileParams,
}
#[repr(C)]
pub struct StorageScene {
    pub scene_name: StringView,
    pub expire_time: u64,
}
#[repr(C)]
pub struct StorageSceneList {
    pub data: *const StorageScene,
    pub len: usize,
}
#[repr(C)]
pub struct Size {
    pub width: i32,
    pub height: i32,
}
#[repr(C)]
pub struct DownloadMessageAttachmentParams {
    pub attachment: *const MessageAttachment,
    pub r#type: i32,
    pub thumb_size: *const Size,
    pub message_client_id: StringView,
    pub save_as: StringView,
}
#[repr(C)]
pub struct GetMediaResourceInfoResult {
    pub url: StringView,
    pub auth_headers: StringMap,
}
