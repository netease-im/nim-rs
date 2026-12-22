/// 聊天室客户端句柄，可复制。它与 IM 的 [`Client`](crate::Client) 独立初始化。
///
/// 同一进程可创建多个实例。复制或丢弃句柄不影响实例的存活时间，请显式调用
/// [`Self::destroy_instance`] 或 [`Self::uninit`]。句柄仅保存实例 ID，销毁后请停止使用所有副本及其服务。
///
/// # 示例
///
/// ```no_run
/// use nim::{ChatroomClient, InitOption};
///
/// fn session(options: InitOption) -> nim::Result<()> {
///     ChatroomClient::init(options)?;
///     let result = ChatroomClient::new_instance().map(|client| client.get_instance_id());
///     let shutdown = ChatroomClient::uninit();
///     result.and(shutdown)
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChatroomClient(pub(crate) u32);
