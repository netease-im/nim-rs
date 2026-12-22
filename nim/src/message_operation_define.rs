use crate::*;
/// 修改消息时提交的新内容、附件及检测、抄送和推送配置。
///
/// # 示例
///
/// ```
/// use nim::ModifyMessageParams;
/// let value = ModifyMessageParams::default();
/// assert!(value.sub_type.is_none());
/// assert!(value.text.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct ModifyMessageParams {
    /// 消息子类型
    pub sub_type: Option<u32>,
    /// 消息内容
    pub text: Option<String>,
    /// 消息附属附件
    pub attachment: Option<MessageAttachment>,
    /// 消息服务端扩展
    pub server_extension: Option<String>,
    /// 反垃圾相关配置
    pub antispam_config: Option<MessageAntispamConfig>,
    /// 路由抄送相关配置
    pub route_config: Option<MessageRouteConfig>,
    /// 推送相关配置
    pub push_config: Option<MessagePushConfig>,
    /// 是否启用本地反垃圾，默认 false。
    pub client_antispam_enabled: bool,
    /// 反垃圾命中后替换的文本
    pub client_antispam_replace: Option<String>,
}
/// 修改消息后返回的消息、错误码及内容安全检测结果。
///
/// # 示例
///
/// ```
/// use nim::ModifyMessageResult;
/// let value = ModifyMessageResult::default();
/// assert_eq!(value.error_code, 200);
/// assert!(value.antispam_result.is_empty());
/// ```
#[derive(Clone, Debug)]
pub struct ModifyMessageResult {
    /// 修改成功后的消息体
    pub message: Message,
    /// 返回错误码，默认 200。
    pub error_code: i32,
    /// 云端反垃圾返回的结果
    pub antispam_result: String,
    /// 客户端本地反垃圾结果
    pub client_antispam_result: ClientAntispamResult,
}
impl Default for ModifyMessageResult {
    fn default() -> Self {
        Self {
            message: Default::default(),
            error_code: 200,
            antispam_result: Default::default(),
            client_antispam_result: Default::default(),
        }
    }
}
/// 撤回消息时提交的附言、扩展信息和推送内容。
///
/// # 示例
///
/// ```
/// use nim::MessageRevokeParams;
/// let value = MessageRevokeParams::default();
/// assert!(value.postscript.is_none());
/// assert!(value.server_extension.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct MessageRevokeParams {
    /// 附言
    pub postscript: Option<String>,
    /// 扩展信息
    pub server_extension: Option<String>,
    /// 推送文案
    pub push_content: Option<String>,
    /// 推送数据
    pub push_payload: Option<String>,
    /// 路由抄送地址
    pub env: Option<String>,
}
/// 查询指定会话消息时使用的时间范围、消息类型和翻页条件。
///
/// # 示例
///
/// ```
/// use nim::MessageListOption;
/// let value = MessageListOption::default();
/// assert!(value.message_types.is_empty());
/// assert!(value.conversation_id.is_empty());
/// ```
#[derive(Clone, Debug)]
pub struct MessageListOption {
    /// 根据消息类型查询会话, 为空表示查询所有消息类型
    pub message_types: Vec<MessageType>,
    /// 会话 ID
    pub conversation_id: String,
    /// 消息查询开始时间, 闭区间，默认 0。
    pub begin_time: u64,
    /// 消息查询结束时间, 闭区间，默认 0。
    pub end_time: u64,
    /// 查询条数，默认 50。
    pub limit: u32,
    /// 锚点消息, 根据锚点消息查询, 不包含该消息
    pub anchor_message: Option<Message>,
    /// 是否反向排序，默认 false。
    pub reverse: bool,
    /// 消息查询方向，默认 Desc。
    pub direction: QueryDirection,
    /// 严格模式, 无法确定消息完整性则返回错误，默认 false。
    pub strict_mode: bool,
    /// 是否只查询本地消息，默认 false。
    pub only_query_local: bool,
}
impl Default for MessageListOption {
    fn default() -> Self {
        Self {
            message_types: Default::default(),
            conversation_id: Default::default(),
            begin_time: Default::default(),
            end_time: Default::default(),
            limit: 50,
            anchor_message: Default::default(),
            reverse: Default::default(),
            direction: Default::default(),
            strict_mode: Default::default(),
            only_query_local: Default::default(),
        }
    }
}
/// 消息列表结果 SDK 10.9.0
///
/// # 示例
///
/// ```
/// use nim::MessageListResult;
/// let value = MessageListResult::default();
/// assert!(value.messages.is_empty());
/// assert!(value.anchor_message.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct MessageListResult {
    /// 消息列表
    pub messages: Vec<Message>,
    /// 锚点消息, 用于下一次查询
    pub anchor_message: Option<Message>,
    /// 是否还有更多消息，默认 false。
    pub has_more: bool,
}
/// 消息查询结果 SDK 10.9.1
///
/// # 示例
///
/// ```
/// use nim::CloudMessageListOption;
/// let value = CloudMessageListOption::default();
/// assert!(value.conversation_id.is_empty());
/// assert_eq!(value.begin_time, 0);
/// ```
#[derive(Clone, Debug)]
pub struct CloudMessageListOption {
    /// 消息所属会话 ID
    pub conversation_id: String,
    /// 消息查询开始时间，小于等于 endTime，默认 0。
    pub begin_time: i64,
    /// 消息查询结束时间，默认 0。
    pub end_time: i64,
    /// 每次查询条数，默认 50
    pub limit: u32,
    /// 消息查询方向，默认 Desc。
    pub direction: QueryDirection,
    /// 根据消息类型查询会话，不指定或空列表，则表示查询所有消息类型
    pub message_types: Vec<MessageType>,
    /// 锚点消息，根据锚点消息查询，不包含该消息
    pub anchor_message: Option<Message>,
}
impl Default for CloudMessageListOption {
    fn default() -> Self {
        Self {
            conversation_id: Default::default(),
            begin_time: Default::default(),
            end_time: Default::default(),
            limit: 50,
            direction: Default::default(),
            message_types: Default::default(),
            anchor_message: Default::default(),
        }
    }
}
/// 查询消息串时使用的消息引用、时间范围、方向和条数限制。
///
/// # 示例
///
/// ```
/// use nim::ThreadMessageListOption;
/// let value = ThreadMessageListOption::default();
/// assert!(value.begin_time.is_none());
/// assert!(value.end_time.is_none());
/// ```
#[derive(Clone, Debug)]
pub struct ThreadMessageListOption {
    /// 需要查询的消息引用，如果该消息为根消息，则参数为当前消息
    pub message_refer: MessageRefer,
    /// 查询开始时间，小于等于 endTime
    pub begin_time: Option<u64>,
    /// 查询结束时间
    pub end_time: Option<u64>,
    /// 锚点消息 ServerId ，该消息必须处于端点，暨消息时间必须等于 beginTime 或 endTime
    pub exclude_message_server_id: Option<String>,
    /// 每次查询条数，默认 50
    pub limit: Option<u32>,
    /// 消息查询方向，如果其它参数都不填，默认 Desc。
    pub direction: Option<QueryDirection>,
}
impl Default for ThreadMessageListOption {
    fn default() -> Self {
        Self {
            message_refer: Default::default(),
            begin_time: Default::default(),
            end_time: Default::default(),
            exclude_message_server_id: Default::default(),
            limit: Default::default(),
            direction: Some(QueryDirection::Desc),
        }
    }
}
/// 消息串查询结果，包含根消息、回复总数及回复列表。
///
/// # 示例
///
/// ```
/// use nim::ThreadMessageListResult;
/// let value = ThreadMessageListResult::default();
/// assert_eq!(value.timestamp, 0);
/// assert_eq!(value.reply_count, 0);
/// ```
#[derive(Clone, Debug, Default)]
pub struct ThreadMessageListResult {
    /// 根消息
    pub message: Message,
    /// thread 聊天里最后一条消息的时间戳，默认 0。
    pub timestamp: u64,
    /// 获取 thread 聊天里的总回复数，默认 0。
    pub reply_count: u32,
    /// 消息回复列表
    pub reply_list: Vec<Message>,
}
native_enum! {
    /// 删除消息模式 SDK 10.8.0
    ///
    /// # 示例
    ///
    /// ```
    /// use nim::ClearHistoryMode;
    /// let value = ClearHistoryMode::All;
    /// assert_eq!(i32::from(value), 0);
    /// ```
    pub enum ClearHistoryMode {
        /// 同时删除云端和本地
        #[default]
        All = 0,
        /// 仅删除本地, 云端拉取可以恢复
        Local = 1,
        /// 仅删除本地, 云端拉取也不可能恢复。状态记录在本地，卸载重装后数据会重新出现 SDK 10.9.0
        LocalIrreparably = 2,
    }
}
/// 清空会话历史消息的范围、漫游处理及多端同步设置。
///
/// # 示例
///
/// ```
/// use nim::ClearHistoryMessageOption;
/// let value = ClearHistoryMessageOption::default();
/// assert!(value.conversation_id.is_empty());
/// assert!(value.delete_roam);
/// ```
#[derive(Clone, Debug)]
pub struct ClearHistoryMessageOption {
    /// 需要清空消息的对应的会话 ID
    pub conversation_id: String,
    /// 是否同步删除漫游消息, 默认删除, 该字段只 P2P 时有效
    pub delete_roam: bool,
    /// 是否多端同步, 默认不同步
    pub online_sync: bool,
    /// 扩展字段, 多端同步时会同步到其它端
    pub server_extension: Option<String>,
    /// 清理消息方式，默认为 ClearHistoryModeAll，表示删除云端和本地
    pub clear_mode: ClearHistoryMode,
}
impl Default for ClearHistoryMessageOption {
    fn default() -> Self {
        Self {
            conversation_id: Default::default(),
            delete_roam: true,
            online_sync: Default::default(),
            server_extension: Default::default(),
            clear_mode: Default::default(),
        }
    }
}
/// 清空删除本地消息参数 SDK 10.9.70
///
/// # 示例
///
/// ```
/// use nim::ClearLocalMessageParams;
/// let value = ClearLocalMessageParams::default();
/// assert_eq!(value.anchor_time, 0);
/// assert!(!value.delete_conversation);
/// ```
#[derive(Clone, Debug, Default)]
pub struct ClearLocalMessageParams {
    /// 清理指定时间之前的所有消息，默认值为 0， 表示当前时间，表示清理当前时间之前的所有消息，单位：毫秒
    pub anchor_time: u64,
    /// 是否同步删除会话入口，主要删除本地会话，默认 false。
    pub delete_conversation: bool,
}
/// 插入本地消息参数 SDK 10.9.76
///
/// # 示例
///
/// ```
/// use nim::MessageInsertParams;
/// let value = MessageInsertParams::default();
/// assert!(value.conversation_id.is_empty());
/// assert!(value.sender_id.is_none());
/// ```
#[derive(Clone, Debug)]
pub struct MessageInsertParams {
    /// 会话 ID，必填
    pub conversation_id: String,
    /// 消息发送者账号，可选，默认为当前登录用户
    pub sender_id: Option<String>,
    /// 消息创建时间，可选，默认使用消息自带时间或 NTP 时间
    pub create_time: Option<u64>,
    /// 是否更新会话的最后一条消息，默认为 true
    pub last_message_update_enabled: bool,
    /// 是否计入未读。显式覆盖消息配置，发送方为当前用户时无效。SDK 10.11.15 起支持，默认 false。
    pub unread_enabled: bool,
}
impl Default for MessageInsertParams {
    fn default() -> Self {
        Self {
            conversation_id: Default::default(),
            sender_id: Default::default(),
            create_time: Default::default(),
            last_message_update_enabled: true,
            unread_enabled: Default::default(),
        }
    }
}
/// 更新本地消息参数 SDK 10.9.0
///
/// # 示例
///
/// ```
/// use nim::UpdateLocalMessageParams;
/// let value = UpdateLocalMessageParams::default();
/// assert!(value.sub_type.is_none());
/// assert!(value.text.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct UpdateLocalMessageParams {
    /// 消息子类型，需要 ＞= 0
    pub sub_type: Option<u32>,
    /// 消息内容
    pub text: Option<String>,
    /// 消息附属附件
    pub attachment: Option<MessageAttachment>,
    /// 消息本地扩展
    pub local_extension: Option<String>,
    /// 消息发送状态 SDK 10.9.1
    pub sending_state: Option<MessageSendingState>,
}
/// 文本翻译参数 SDK 10.9.75
///
/// # 示例
///
/// ```
/// use nim::TextTranslateParams;
/// let value = TextTranslateParams::default();
/// assert!(value.text.is_empty());
/// assert!(value.source_language.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct TextTranslateParams {
    /// 需要翻译的文本信息, 最大长度 5000 字符, 不能为空
    pub text: String,
    /// 输入文本对应的语言, 如果不传或为空则默认为自动识别 ("auto") 支持输入 "auto" 表示自动识别
    pub source_language: Option<String>,
    /// 文本翻译的目标语言, 不能为空 示例: "en", 更多支持的语言代码请参考官方文档
    pub target_language: String,
}
/// 文本翻译结果 SDK 10.9.75
///
/// # 示例
///
/// ```
/// use nim::TextTranslationResult;
/// let value = TextTranslationResult::default();
/// assert!(value.translated_text.is_empty());
/// assert!(value.source_language.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct TextTranslationResult {
    /// 翻译结果文本
    pub translated_text: String,
    /// 输入文本对应的语言, 支持的语言代码请参考官方文档
    pub source_language: String,
    /// 翻译结果文本对应的语言, 支持的语言代码请参考官方文档
    pub target_language: String,
}
/// 消息标记记录，包含目标消息、操作者和扩展信息。
///
/// # 示例
///
/// ```
/// use nim::MessagePin;
/// let value = MessagePin::default();
/// assert!(value.operator_id.is_empty());
/// assert!(value.server_extension.is_none());
/// ```
#[derive(Clone, Debug, Default)]
pub struct MessagePin {
    /// pin 消息引用
    pub message_refer: MessageRefer,
    /// 操作者 ID
    pub operator_id: String,
    /// 扩展字段
    pub server_extension: Option<String>,
    /// 创建时间，默认 0。
    pub create_time: u64,
    /// 更新时间，默认 0。
    pub update_time: u64,
}
/// 消息快捷评论的推送内容及角标设置。
///
/// # 示例
///
/// ```
/// use nim::MessageQuickCommentPushConfig;
/// let value = MessageQuickCommentPushConfig::default();
/// assert!(value.need_push);
/// assert!(value.need_badge);
/// ```
#[derive(Clone, Debug)]
pub struct MessageQuickCommentPushConfig {
    /// 是否需要推送，默认 true。
    pub need_push: bool,
    /// 是否需要角标，默认 true。
    pub need_badge: bool,
    /// 推送标题
    pub push_title: String,
    /// 推送内容
    pub push_content: String,
    /// 推送自定义字段
    pub push_payload: String,
}
impl Default for MessageQuickCommentPushConfig {
    fn default() -> Self {
        Self {
            need_push: true,
            need_badge: true,
            push_title: Default::default(),
            push_content: Default::default(),
            push_payload: Default::default(),
        }
    }
}
/// 消息快捷评论记录，包含目标消息、评论者和评论索引。
///
/// # 示例
///
/// ```
/// use nim::MessageQuickComment;
/// let value = MessageQuickComment::default();
/// assert!(value.operator_id.is_empty());
/// assert_eq!(value.index, 0);
/// ```
#[derive(Clone, Debug, Default)]
pub struct MessageQuickComment {
    /// 消息引用
    pub message_refer: MessageRefer,
    /// 操作者 ID
    pub operator_id: String,
    /// 评论索引，默认 0。
    pub index: u64,
    /// 扩展字段
    pub server_extension: Option<String>,
    /// 创建时间
    pub create_time: Option<u64>,
}
/// 新增收藏时提交的类型、内容、扩展信息和唯一标识。
///
/// # 示例
///
/// ```
/// use nim::AddCollectionParams;
/// let value = AddCollectionParams::default();
/// assert_eq!(value.collection_type, 0);
/// assert!(value.collection_data.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct AddCollectionParams {
    /// 收藏类型，默认 0。
    pub collection_type: u32,
    /// 收藏数据
    pub collection_data: String,
    /// 扩展字段
    pub server_extension: Option<String>,
    /// 去重唯一 ID，如果 ID 相同，则不会新增收藏，只更新之前的收藏内容
    pub unique_id: Option<String>,
}
/// 单条收藏记录，包含收藏内容、类型和时间信息。
///
/// # 示例
///
/// ```
/// use nim::Collection;
/// let value = Collection::default();
/// assert!(value.collection_id.is_empty());
/// assert_eq!(value.collection_type, 0);
/// ```
#[derive(Clone, Debug, Default)]
pub struct Collection {
    /// 收藏信息服务端 ID
    pub collection_id: String,
    /// 收藏索引，默认 0。
    pub collection_type: u32,
    /// 收藏数据
    pub collection_data: String,
    /// 扩展字段
    pub server_extension: Option<String>,
    /// 去重唯一 ID
    pub unique_id: Option<String>,
    /// 创建时间，默认 0。
    pub create_time: u64,
    /// 更新时间，默认 0。
    pub update_time: u64,
}
/// 按类型、时间范围和查询方向分页获取收藏的条件。
///
/// # 示例
///
/// ```
/// use nim::CollectionOption;
/// let value = CollectionOption::default();
/// assert_eq!(value.begin_time, 0);
/// assert_eq!(value.end_time, 0);
/// ```
#[derive(Clone, Debug)]
pub struct CollectionOption {
    /// 查询开始时间区间, 闭区间，默认 0。
    pub begin_time: u64,
    /// 查询结束时间区间, 闭区间, 0 表示当前时间，默认 0。
    pub end_time: u64,
    /// 查询锚点
    pub anchor_collection: Option<Collection>,
    /// 查询方向，默认 Desc。
    pub direction: QueryDirection,
    /// 每次查询收藏条数，默认 100。
    pub limit: u32,
    /// 收藏类型，默认 0。
    pub collection_type: u32,
}
impl Default for CollectionOption {
    fn default() -> Self {
        Self {
            begin_time: Default::default(),
            end_time: Default::default(),
            anchor_collection: Default::default(),
            direction: Default::default(),
            limit: 100,
            collection_type: Default::default(),
        }
    }
}
/// 分页查询收藏时返回的本页记录和收藏总数。
///
/// # 示例
///
/// ```
/// use nim::CollectionListResult;
/// let value = CollectionListResult::default();
/// assert_eq!(value.total_count, 0);
/// assert!(value.collection_list.is_empty());
/// ```
#[derive(Clone, Debug, Default)]
pub struct CollectionListResult {
    /// 总收藏条数，默认 0。
    pub total_count: u32,
    /// 本次分页查询返回的收藏列表
    pub collection_list: Vec<Collection>,
}
