use crate::*;
impl UploadFileParams {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::UploadFileParams {
        sys::UploadFileParams {
            file_path: self.file_path.as_str().into(),
            scene_name: self.scene_name.as_str().into(),
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::UploadFileParams) -> Self {
        Self {
            file_path: text(raw.file_path),
            scene_name: text(raw.scene_name),
        }
    }
}
impl UploadFileTask {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::UploadFileTask {
        sys::UploadFileTask {
            task_id: self.task_id.as_str().into(),
            upload_params: self.upload_params.to_raw(inputs),
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::UploadFileTask) -> Self {
        Self {
            task_id: text(raw.task_id),
            upload_params: UploadFileParams::from_raw(&raw.upload_params),
        }
    }
}
impl StorageScene {
    pub(crate) unsafe fn from_raw(raw: &sys::StorageScene) -> Self {
        Self {
            scene_name: text(raw.scene_name),
            expire_time: raw.expire_time,
        }
    }
}
impl Size {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::Size {
        sys::Size {
            width: self.width,
            height: self.height,
        }
    }
}
impl DownloadMessageAttachmentParams {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::DownloadMessageAttachmentParams {
        sys::DownloadMessageAttachmentParams {
            attachment: self
                .attachment
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            r#type: i32::from(self.r#type),
            thumb_size: self
                .thumb_size
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            message_client_id: optional_view(self.message_client_id.as_deref()),
            save_as: optional_view(self.save_as.as_deref()),
        }
    }
}
impl GetMediaResourceInfoResult {
    pub(crate) unsafe fn from_raw(raw: &sys::GetMediaResourceInfoResult) -> Self {
        Self {
            url: text(raw.url),
            auth_headers: slice(raw.auth_headers.data, raw.auth_headers.len)
                .iter()
                .map(|v| (text(v.key), text(v.value)))
                .collect(),
        }
    }
}
