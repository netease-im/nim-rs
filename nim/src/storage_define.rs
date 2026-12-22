use crate::*;
/// 创建文件上传任务时指定的本地文件路径和存储场景。
///
/// # 示例
///
/// ```
/// use nim::UploadFileParams;
/// let value = UploadFileParams::default();
/// assert!(value.file_path.is_empty());
/// assert!(value.scene_name.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct UploadFileParams {
    /// 文件地址
    pub file_path: String,
    /// 场景名
    pub scene_name: String,
}
/// 文件上传任务，包含唯一任务标识及创建时的上传参数。
///
/// # 示例
///
/// ```
/// use nim::UploadFileTask;
/// let value = UploadFileTask::default();
/// assert!(value.task_id.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct UploadFileTask {
    /// 上传任务 ID
    pub task_id: String,
    /// 上传任务参数
    pub upload_params: UploadFileParams,
}
/// 文件存储场景名称和文件过期策略。
///
/// # 示例
///
/// ```
/// use nim::StorageScene;
/// let value = StorageScene::default();
/// assert!(value.scene_name.is_empty());
/// assert_eq!(value.expire_time, 0);
/// ```
#[derive(Clone, Debug, Default)]
pub struct StorageScene {
    /// 场景名
    pub scene_name: String,
    /// 过期时间, 单位秒, 0 表示不过期，默认 0。
    pub expire_time: u64,
}
native_enum! {
    /// 要下载的附件资源类型，可选择原文件、缩略图或视频封面。
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::DownloadAttachmentType;
    /// let value = DownloadAttachmentType::Source;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum DownloadAttachmentType {
        /// 原始资源，支持全部有附件的类型
        #[default]
        Source = 0,
        /// 图片缩略图，仅支持图片类附件
        Thumbnail = 1,
        /// 视频封面，仅支持视频类附件
        VideoCover = 2,
    }
}
/// 媒体资源的宽度和高度。
///
/// # 示例
///
/// ```
/// use nim::Size;
/// let value = Size::default();
/// assert_eq!(value.width, 0);
/// assert_eq!(value.height, 0);
/// ```
#[derive(Clone, Debug, Default)]
pub struct Size {
    /// 宽，默认 0。
    pub width: i32,
    /// 高，默认 0。
    pub height: i32,
}
/// 下载消息附件资源请求参数
///
/// # 示例
///
/// ```
/// use nim::DownloadMessageAttachmentParams;
/// let value = DownloadMessageAttachmentParams::default();
/// assert!(value.attachment.is_none());
/// assert_eq!(value.r#type, nim::DownloadAttachmentType::Source);
/// ```
#[derive(Clone, Debug, Default)]
pub struct DownloadMessageAttachmentParams {
    /// 消息附件信息
    pub attachment: Option<MessageAttachment>,
    /// 要下载附件的类型 DownloadAttachmentType，默认 Source。
    pub r#type: DownloadAttachmentType,
    /// 如果下载的是缩略图或者视频封面，通过该参数指定缩略图大小或视频封面大小
    pub thumb_size: Option<Size>,
    /// 消息客户端 ID，如果指定了该参数将下载完成后的本地附件保存路径更新到消息数据库中，下一次查询时将直接返回对应的路径
    pub message_client_id: Option<String>,
    /// 附件保存路径，如未指定 SDK 将下载到登录用户缓存目录，如指定该参数则以指定的路径为准
    pub save_as: Option<String>,
}
/// 媒体资源的完整下载地址及下载时须附带的鉴权请求头。
///
/// # 示例
///
/// ```
/// use nim::GetMediaResourceInfoResult;
/// let value = GetMediaResourceInfoResult::default();
/// assert!(value.url.is_empty());
/// assert!(value.auth_headers.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct GetMediaResourceInfoResult {
    /// 附件资源完整下载地址
    pub url: String,
    /// 下载该资源所需的鉴权信息，当列表为空时则代表不需要鉴权，若不为空则需要将该列表添加到请求时的 Header 中
    pub auth_headers: BTreeMap<String, String>,
}
/// 文件存储服务。默认访问 IM 存储，聊天室存储按实例 ID 访问。异步请求在关闭时取消等待，丢弃 Future 不会撤销已提交的原生操作。
///
/// # 示例
///
/// ```no_run
/// fn get() -> nim::Result<nim::StorageService> {
///     nim::Client::storage_service()
/// }
/// ```
#[derive(Clone, Copy)]
pub struct StorageService(pub(crate) Option<u32>);
