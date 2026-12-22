use crate::*;
unsafe extern "C" fn on_create_upload_file_task(
    value: *const sys::UploadFileTask,
    result: *mut c_void,
) {
    let value = &*value;
    *result.cast::<Option<UploadFileTask>>() = Some(UploadFileTask::from_raw(value));
}
unsafe extern "C" fn on_get_storage_scene_list(
    value: *const sys::StorageSceneList,
    result: *mut c_void,
) {
    let value = &*value;
    *result.cast::<Option<Vec<StorageScene>>>() = Some(
        slice(value.data, value.len)
            .iter()
            .map(|v| StorageScene::from_raw(v))
            .collect(),
    );
}
unsafe extern "C" fn receive_get_media_resource_info_result(
    value: *const sys::GetMediaResourceInfoResult,
    user_data: *mut c_void,
) {
    request::result(
        user_data,
        value.as_ref(),
        |value| -> GetMediaResourceInfoResult { GetMediaResourceInfoResult::from_raw(value) },
    );
}
impl StorageService {
    /// 添加自定义存储场景, 需在登录前调用
    /// - `scene_name` 自定义存储场景
    /// - `expire_time` 文件过期时长，单位秒，0 表示不过期。
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化或聊天室实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// fn add_custom_storage_scene(service: &StorageService, scene_name: &str, expire_time: u64) -> Result<()> {
    ///     service.add_custom_storage_scene(scene_name, expire_time)
    /// }
    /// ```
    pub fn add_custom_storage_scene(&self, scene_name: &str, expire_time: u64) -> Result<()> {
        let run = || {
            check(unsafe {
                sys::nim_storage_service_add_custom_storage_scene(
                    self.0.as_ref().map_or(std::ptr::null(), std::ptr::from_ref),
                    scene_name.into(),
                    expire_time,
                )
            })
        };
        if let Some(id) = self.0 {
            chatroom_client::with_instance(id, run)
        } else {
            with_service(run)
        }
    }
    /// 创建文件上传任务
    /// - `file_params` 文件上传的相关参数
    ///
    /// 成功时返回供上传和取消操作使用的任务。客户端未初始化或聊天室实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// fn create_upload_file_task(service: &StorageService, file_params: &UploadFileParams) -> Result<UploadFileTask> {
    ///     service.create_upload_file_task(file_params)
    /// }
    /// ```
    pub fn create_upload_file_task(
        &self,
        file_params: &UploadFileParams,
    ) -> Result<UploadFileTask> {
        let run = || {
            let mut result: Option<UploadFileTask> = None;
            let inputs = &Inputs::default();
            check(unsafe {
                sys::nim_storage_service_create_upload_file_task(
                    self.0.as_ref().map_or(std::ptr::null(), std::ptr::from_ref),
                    &file_params.to_raw(inputs),
                    Some(on_create_upload_file_task),
                    ptr(&mut result),
                )
            })?;
            result.ok_or_else(|| Error::new(ErrorCode::Internal, "missing native result"))
        };
        if let Some(id) = self.0 {
            chatroom_client::with_instance(id, run)
        } else {
            with_service(run)
        }
    }
    /// 文件上传
    /// - `file_task` 创建上传任务时返回的任务对象。
    /// - `progress` 可选的 SDK 线程进度回调，范围 0 至 100。传入 `None` 时不注册进度回调。
    ///
    /// 成功时返回 `String`。客户端未初始化或聊天室实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn upload_file(service: &StorageService, file_task: &UploadFileTask, progress: Option<ProgressCallback>) -> Result<String> {
    ///     service.upload_file(file_task, progress).await
    /// }
    /// ```
    pub async fn upload_file(
        &self,
        file_task: &UploadFileTask,
        progress: Option<ProgressCallback>,
    ) -> Result<String> {
        request::run(self.0, progress, |failure, progress, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_storage_service_upload_file(
                self.0.as_ref().map_or(std::ptr::null(), std::ptr::from_ref),
                &file_task.to_raw(inputs),
                Some(request::string),
                failure,
                progress,
                user_data,
            )
        })
        .await
    }
    /// 取消文件上传
    /// - `file_task` 需要停止的上传任务。
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化或聊天室实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn cancel_upload_file(service: &StorageService, file_task: &UploadFileTask) -> Result<()> {
    ///     service.cancel_upload_file(file_task).await
    /// }
    /// ```
    pub async fn cancel_upload_file(&self, file_task: &UploadFileTask) -> Result<()> {
        request::run(self.0, None, |failure, _, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_storage_service_cancel_upload_file(
                self.0.as_ref().map_or(std::ptr::null(), std::ptr::from_ref),
                &file_task.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 下载文件
    /// - `url` 文件 URL
    /// - `save_path` 文件保存路径
    /// - `progress` 可选的 SDK 线程进度回调，范围 0 至 100。传入 `None` 时不注册进度回调。
    ///
    /// 成功时返回 `String`。客户端未初始化或聊天室实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn download_file(service: &StorageService, url: &str, save_path: &str, progress: Option<ProgressCallback>) -> Result<String> {
    ///     service.download_file(url, save_path, progress).await
    /// }
    /// ```
    pub async fn download_file(
        &self,
        url: &str,
        save_path: &str,
        progress: Option<ProgressCallback>,
    ) -> Result<String> {
        request::run(self.0, progress, |failure, progress, user_data| unsafe {
            sys::nim_storage_service_download_file(
                self.0.as_ref().map_or(std::ptr::null(), std::ptr::from_ref),
                url.into(),
                save_path.into(),
                Some(request::string),
                failure,
                progress,
                user_data,
            )
        })
        .await
    }
    /// 取消下载任务
    /// - `url` 下载地址，SDK 内部会根据下载地址决定取消哪个任务
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化或聊天室实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn cancel_download_file(service: &StorageService, url: &str) -> Result<()> {
    ///     service.cancel_download_file(url).await
    /// }
    /// ```
    pub async fn cancel_download_file(&self, url: &str) -> Result<()> {
        request::run(self.0, None, |failure, _, user_data| unsafe {
            sys::nim_storage_service_cancel_download_file(
                self.0.as_ref().map_or(std::ptr::null(), std::ptr::from_ref),
                url.into(),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 查询存储场景列表
    ///
    /// 成功时返回已注册的存储场景列表。客户端未初始化或聊天室实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// fn get_storage_scene_list(service: &StorageService) -> Result<Vec<StorageScene>> {
    ///     service.get_storage_scene_list()
    /// }
    /// ```
    pub fn get_storage_scene_list(&self) -> Result<Vec<StorageScene>> {
        let run = || {
            let mut result: Option<Vec<StorageScene>> = None;
            check(unsafe {
                sys::nim_storage_service_get_storage_scene_list(
                    self.0.as_ref().map_or(std::ptr::null(), std::ptr::from_ref),
                    Some(on_get_storage_scene_list),
                    ptr(&mut result),
                )
            })?;
            result.ok_or_else(|| Error::new(ErrorCode::Internal, "missing native result"))
        };
        if let Some(id) = self.0 {
            chatroom_client::with_instance(id, run)
        } else {
            with_service(run)
        }
    }
    /// 短链接转长链接
    /// - `url` 文件远程地址
    ///
    /// 成功时返回完整下载地址。客户端未初始化或聊天室实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn short_url_to_long(service: &StorageService, url: &str) -> Result<String> {
    ///     service.short_url_to_long(url).await
    /// }
    /// ```
    pub async fn short_url_to_long(&self, url: &str) -> Result<String> {
        request::run(self.0, None, |failure, _, user_data| unsafe {
            sys::nim_storage_service_short_url_to_long(
                self.0.as_ref().map_or(std::ptr::null(), std::ptr::from_ref),
                url.into(),
                Some(request::string),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 下载消息附件
    /// - `download_param` 下载参数 DownloadMessageAttachmentParams
    /// - `progress` 可选的 SDK 线程进度回调，范围 0 至 100。传入 `None` 时不注册进度回调。
    ///
    /// 成功时返回下载成功后的本地文件路径。客户端未初始化或聊天室实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn download_attachment(service: &StorageService, download_param: &DownloadMessageAttachmentParams, progress: Option<ProgressCallback>) -> Result<String> {
    ///     service.download_attachment(download_param, progress).await
    /// }
    /// ```
    pub async fn download_attachment(
        &self,
        download_param: &DownloadMessageAttachmentParams,
        progress: Option<ProgressCallback>,
    ) -> Result<String> {
        request::run(self.0, progress, |failure, progress, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_storage_service_download_attachment(
                self.0.as_ref().map_or(std::ptr::null(), std::ptr::from_ref),
                &download_param.to_raw(inputs),
                Some(request::string),
                failure,
                progress,
                user_data,
            )
        })
        .await
    }
    /// 获取图片消息中的图片缩略图
    /// - `attachment` 消息附件
    /// - `thumb_size` 图片缩略图的尺寸，若不指定则使用默认 150x150
    ///
    /// 成功时返回图片缩略图的 URL。客户端未初始化或聊天室实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_image_thumb_url(service: &StorageService, attachment: Option<&MessageAttachment>, thumb_size: Option<&Size>) -> Result<GetMediaResourceInfoResult> {
    ///     service.get_image_thumb_url(attachment, thumb_size).await
    /// }
    /// ```
    pub async fn get_image_thumb_url(
        &self,
        attachment: Option<&MessageAttachment>,
        thumb_size: Option<&Size>,
    ) -> Result<GetMediaResourceInfoResult> {
        request::run(self.0, None, |failure, _, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_storage_service_get_image_thumb_url(
                self.0.as_ref().map_or(std::ptr::null(), std::ptr::from_ref),
                attachment.map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
                thumb_size.map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
                Some(receive_get_media_resource_info_result),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 获取视频消息中的视频封面
    /// - `attachment` 消息附件
    /// - `thumb_size` 视频封面的尺寸，若不指定则使用默认 150x150
    ///
    /// 成功时返回视频封面的 URL。客户端未初始化或聊天室实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_video_cover_url(service: &StorageService, attachment: Option<&MessageAttachment>, thumb_size: Option<&Size>) -> Result<GetMediaResourceInfoResult> {
    ///     service.get_video_cover_url(attachment, thumb_size).await
    /// }
    /// ```
    pub async fn get_video_cover_url(
        &self,
        attachment: Option<&MessageAttachment>,
        thumb_size: Option<&Size>,
    ) -> Result<GetMediaResourceInfoResult> {
        request::run(self.0, None, |failure, _, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_storage_service_get_video_cover_url(
                self.0.as_ref().map_or(std::ptr::null(), std::ptr::from_ref),
                attachment.map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
                thumb_size.map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
                Some(receive_get_media_resource_info_result),
                failure,
                user_data,
            )
        })
        .await
    }
}
