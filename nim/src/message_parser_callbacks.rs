//! IM 和聊天室消息附件解析、IM 消息过滤的同步回调。

use crate::Message;

/// 自定义消息（类型 100）的附件解析器。参数依次为原始附件文本和业务子类型。
/// 返回 `Some(text)` 将该文本作为解析结果，`Some(String::new())` 表示已处理且结果为空。
/// 返回 `None`、返回含 NUL 的文本或回调 panic 时，继续尝试其他解析器。
/// 解析器可能在 SDK 工作线程或 API 调用线程同步执行。参数仅在本次调用期间有效，
/// 请勿阻塞或重入 SDK。
///
/// # 示例
///
/// ```
/// let parser: nim::MessageCustomAttachmentParser = Box::new(|raw, sub_type| {
///     (sub_type == 7).then(|| raw.trim().to_owned())
/// });
/// assert_eq!(parser(" ready ", 7).as_deref(), Some("ready"));
/// assert!(parser("other", 8).is_none());
/// ```
pub type MessageCustomAttachmentParser = Box<dyn Fn(&str, i32) -> Option<String> + Send + Sync>;

/// 单个聊天室实例的自定义消息附件解析器。参数、返回值和线程要求与
/// [`MessageCustomAttachmentParser`] 相同，仅处理注册实例的消息。
///
/// # 示例
///
/// ```
/// let parser: nim::ChatroomMessageCustomAttachmentParser = Box::new(|raw, sub_type| {
///     (sub_type == 9).then(|| raw.to_uppercase())
/// });
/// assert_eq!(parser("ready", 9).as_deref(), Some("READY"));
/// ```
pub type ChatroomMessageCustomAttachmentParser = MessageCustomAttachmentParser;

/// IM 消息过滤器。SDK 同步传入消息，返回 `true` 忽略，返回 `false` 保留。
/// 消息引用仅在回调期间有效。请勿阻塞或重入 SDK。回调 panic 时保留消息。
///
/// # 示例
///
/// ```
/// let filter: nim::MessageFilter = Box::new(|message| message.sender_id == "muted");
/// let message = nim::Message { sender_id: "muted".into(), ..Default::default() };
/// assert!(filter(&message));
/// ```
pub type MessageFilter = Box<dyn Fn(&Message) -> bool + Send + Sync>;
