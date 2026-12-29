use crate::*;
use std::ffi::c_void;
bridge_api! {
    pub fn nim_storage_service_add_custom_storage_scene(
        instance_id: *const u32,
        scene_name: StringView,
        expire_time: u64,
    ) -> crate::Error;
    pub fn nim_storage_service_create_upload_file_task(
        instance_id: *const u32,
        file_params: *const UploadFileParams,
        callback: Option<unsafe extern "C" fn(*const crate::UploadFileTask, *mut c_void)>,
        user_data: *mut c_void,
    ) -> crate::Error;
    pub fn nim_storage_service_upload_file(
        instance_id: *const u32,
        file_task: *const UploadFileTask,
        success: Option<unsafe extern "C" fn(crate::StringView, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        progress: Option<unsafe extern "C" fn(u32, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_storage_service_cancel_upload_file(
        instance_id: *const u32,
        file_task: *const UploadFileTask,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_storage_service_download_file(
        instance_id: *const u32,
        url: StringView,
        save_path: StringView,
        success: Option<unsafe extern "C" fn(crate::StringView, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        progress: Option<unsafe extern "C" fn(u32, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_storage_service_cancel_download_file(
        instance_id: *const u32,
        url: StringView,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_storage_service_get_storage_scene_list(
        instance_id: *const u32,
        callback: Option<unsafe extern "C" fn(*const crate::StorageSceneList, *mut c_void)>,
        user_data: *mut c_void,
    ) -> crate::Error;
    pub fn nim_storage_service_short_url_to_long(
        instance_id: *const u32,
        url: StringView,
        success: Option<unsafe extern "C" fn(crate::StringView, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_storage_service_download_attachment(
        instance_id: *const u32,
        download_param: *const DownloadMessageAttachmentParams,
        success: Option<unsafe extern "C" fn(crate::StringView, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        progress: Option<unsafe extern "C" fn(u32, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_storage_service_get_image_thumb_url(
        instance_id: *const u32,
        attachment: *const MessageAttachment,
        thumb_size: *const Size,
        success: Option<
            unsafe extern "C" fn(*const crate::GetMediaResourceInfoResult, *mut c_void),
        >,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_storage_service_get_video_cover_url(
        instance_id: *const u32,
        attachment: *const MessageAttachment,
        thumb_size: *const Size,
        success: Option<
            unsafe extern "C" fn(*const crate::GetMediaResourceInfoResult, *mut c_void),
        >,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
}
