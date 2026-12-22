use crate::*;
use listener::Subscribers;
pub(crate) static LISTENERS: Subscribers<MessageListener> = Subscribers::new();

impl MessageService {
    /// 只接收新消息批次。保留批次内顺序，不接收回执或发送状态。错误及退订方式同 [`Self::subscribe`]。
    ///
    /// ```no_run
    /// use futures_util::StreamExt;
    /// use nim::{MessageService, Result};
    ///
    /// async fn receive(service: &MessageService) -> Result<()> {
    ///     let mut messages = service.subscribe_received()?;
    ///     while let Some(batch) = messages.next().await {
    ///         println!("{}", batch?.len());
    ///     }
    ///     Ok(())
    /// }
    /// ```
    pub fn subscribe_received(&self) -> Result<EventStream<Vec<Message>>> {
        let (tx, stream) = event_stream::channel();
        let subscription = self.subscribe_listener(MessageListener {
            on_receive_messages: forward!(tx, |messages| messages.to_vec()),
            ..Default::default()
        })?;
        Ok(stream.attach(subscription))
    }

    /// 订阅 [`MessageEvent`]。每次调用返回独立的有界事件流，丢弃流即退订。
    /// 客户端未初始化、实例失效或原生注册失败时返回错误。慢消费者处理见 [`EventStream`]。
    ///
    /// ```no_run
    /// use futures_util::StreamExt;
    /// use nim::{MessageService, MessageEvent, Result};
    ///
    /// async fn watch(service: &MessageService, mut handle: impl FnMut(MessageEvent)) -> Result<()> {
    ///     let mut events = service.subscribe()?;
    ///     while let Some(event) = events.next().await {
    ///         handle(event?);
    ///     }
    ///     Ok(())
    /// }
    /// ```
    pub fn subscribe(&self) -> Result<EventStream<MessageEvent>> {
        let (tx, stream) = event_stream::channel();
        let subscription = self.subscribe_listener(MessageListener::events(tx))?;
        Ok(stream.attach(subscription))
    }

    pub(crate) fn subscribe_listener(&self, listener: MessageListener) -> Result<Subscription> {
        unsafe {
            listener::subscribe_native(
                &LISTENERS,
                listener,
                message_dispatch::message_listener,
                sys::nim_message_service_add_message_listener,
                sys::nim_message_service_remove_message_listener,
                sys::nim_message_service_release_message_listener,
            )
        }
    }

    /// 发送消息
    /// - `message` 要发送的消息
    /// - `conversation_id` 发送目标会话
    /// - `params` 发送参数
    /// - `progress` 可选的 SDK 线程进度回调，范围 0 至 100。传入 `None` 时不注册进度回调。
    ///
    /// 成功时返回 `SendMessageResult`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn send_text(service: &MessageService, conversation_id: &str) -> Result<SendMessageResult> {
    ///     let message = Message::text("hello")?;
    ///     service.send_message(&message, conversation_id, &Default::default(), None).await
    /// }
    /// ```
    pub async fn send_message(
        &self,
        message: &Message,
        conversation_id: &str,
        params: &SendMessageParams,
        progress: Option<ProgressCallback>,
    ) -> Result<SendMessageResult> {
        request::run(None, progress, |failure, progress, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_send_message(
                &message.to_raw(inputs),
                conversation_id.into(),
                &params.to_raw(inputs),
                Some(request::send_message_result),
                failure,
                progress,
                user_data,
            )
        })
        .await
    }
    /// 回复消息
    /// - `message` 要发送的消息
    /// - `reply_message` 被回复的消息
    /// - `params` 发送参数
    /// - `progress` 可选的 SDK 线程进度回调，范围 0 至 100。传入 `None` 时不注册进度回调。
    ///
    /// 成功时返回 `SendMessageResult`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn reply_message(service: &MessageService, message: &Message, reply_message: &Message, params: &SendMessageParams, progress: Option<ProgressCallback>) -> Result<SendMessageResult> {
    ///     service.reply_message(message, reply_message, params, progress).await
    /// }
    /// ```
    pub async fn reply_message(
        &self,
        message: &Message,
        reply_message: &Message,
        params: &SendMessageParams,
        progress: Option<ProgressCallback>,
    ) -> Result<SendMessageResult> {
        request::run(None, progress, |failure, progress, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_reply_message(
                &message.to_raw(inputs),
                &reply_message.to_raw(inputs),
                &params.to_raw(inputs),
                Some(request::send_message_result),
                failure,
                progress,
                user_data,
            )
        })
        .await
    }
    /// 更新消息
    /// - `message` 需要修改的消息体
    /// - `params` 修改消息相关配置参数
    ///
    /// 成功时返回 `ModifyMessageResult`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn modify_message(service: &MessageService, message: &Message, params: &ModifyMessageParams) -> Result<ModifyMessageResult> {
    ///     service.modify_message(message, params).await
    /// }
    /// ```
    pub async fn modify_message(
        &self,
        message: &Message,
        params: &ModifyMessageParams,
    ) -> Result<ModifyMessageResult> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_modify_message(
                &message.to_raw(inputs),
                &params.to_raw(inputs),
                Some(crate::message_dispatch::receive_modify_message_result),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 撤回消息
    /// - `message` 要撤回的消息
    /// - `params` 撤回附言、扩展信息和推送内容。
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn revoke_message(service: &MessageService, message: &Message, params: &MessageRevokeParams) -> Result<()> {
    ///     service.revoke_message(message, params).await
    /// }
    /// ```
    pub async fn revoke_message(
        &self,
        message: &Message,
        params: &MessageRevokeParams,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_revoke_message(
                &message.to_raw(inputs),
                &params.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 查询消息
    /// - `option` 查询消息配置选项
    ///
    /// 成功时返回 `Vec<Message>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_message_list(service: &MessageService, option: &MessageListOption) -> Result<Vec<Message>> {
    ///     service.get_message_list(option).await
    /// }
    /// ```
    pub async fn get_message_list(&self, option: &MessageListOption) -> Result<Vec<Message>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_get_message_list(
                &option.to_raw(inputs),
                Some(crate::message_dispatch::receive_message_list),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 查询消息。SDK 10.9.0 起支持。
    /// - `option` 查询消息配置选项
    ///
    /// 成功时返回 `MessageListResult`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_message_list_ex(service: &MessageService, option: &MessageListOption) -> Result<MessageListResult> {
    ///     service.get_message_list_ex(option).await
    /// }
    /// ```
    pub async fn get_message_list_ex(
        &self,
        option: &MessageListOption,
    ) -> Result<MessageListResult> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_get_message_list_ex(
                &option.to_raw(inputs),
                Some(crate::message_dispatch::receive_message_list_result),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 查询云端消息，默认不入库。SDK 10.9.1 起支持。
    /// - `option` 查询消息配置选项
    ///
    /// 成功时返回 `MessageListResult`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_cloud_message_list(service: &MessageService, option: &CloudMessageListOption) -> Result<MessageListResult> {
    ///     service.get_cloud_message_list(option).await
    /// }
    /// ```
    pub async fn get_cloud_message_list(
        &self,
        option: &CloudMessageListOption,
    ) -> Result<MessageListResult> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_get_cloud_message_list(
                &option.to_raw(inputs),
                Some(crate::message_dispatch::receive_message_list_result),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 根据 ID 列表查询消息
    /// - `message_client_ids` 消息客户端 ID 列表
    ///
    /// 成功时返回 `Vec<Message>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_message_list_by_ids(service: &MessageService, message_client_ids: &[String]) -> Result<Vec<Message>> {
    ///     service.get_message_list_by_ids(message_client_ids).await
    /// }
    /// ```
    pub async fn get_message_list_by_ids(
        &self,
        message_client_ids: &[String],
    ) -> Result<Vec<Message>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_get_message_list_by_ids(
                sys::StringList {
                    data: inputs.list(
                        message_client_ids
                            .iter()
                            .map(|item| item.as_str().into())
                            .collect(),
                    ),
                    len: message_client_ids.len(),
                },
                Some(crate::message_dispatch::receive_message_list),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 根据消息引用列表查询消息
    /// - `message_refers` 消息引用列表
    ///
    /// 成功时返回 `Vec<Message>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_message_list_by_refers(service: &MessageService, message_refers: &[MessageRefer]) -> Result<Vec<Message>> {
    ///     service.get_message_list_by_refers(message_refers).await
    /// }
    /// ```
    pub async fn get_message_list_by_refers(
        &self,
        message_refers: &[MessageRefer],
    ) -> Result<Vec<Message>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_get_message_list_by_refers(
                sys::MessageReferList {
                    data: inputs.list(
                        message_refers
                            .iter()
                            .map(|item| item.to_raw(inputs))
                            .collect(),
                    ),
                    len: message_refers.len(),
                },
                Some(crate::message_dispatch::receive_message_list),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 查询 thread 聊天云端消息列表
    /// - `thread_message_list_option` 消息串的目标消息、时间范围和分页条件。
    ///
    /// 成功时返回 `ThreadMessageListResult`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_thread_message_list(service: &MessageService, thread_message_list_option: &ThreadMessageListOption) -> Result<ThreadMessageListResult> {
    ///     service.get_thread_message_list(thread_message_list_option).await
    /// }
    /// ```
    pub async fn get_thread_message_list(
        &self,
        thread_message_list_option: &ThreadMessageListOption,
    ) -> Result<ThreadMessageListResult> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_get_thread_message_list(
                &thread_message_list_option.to_raw(inputs),
                Some(crate::message_dispatch::receive_thread_message_list_result),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 查询 thread 聊天本地消息列表
    /// - `message_refer` 要在本地查询的消息串中的消息引用。
    ///
    /// 成功时返回 `ThreadMessageListResult`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_local_thread_message_list(service: &MessageService, message_refer: &MessageRefer) -> Result<ThreadMessageListResult> {
    ///     service.get_local_thread_message_list(message_refer).await
    /// }
    /// ```
    pub async fn get_local_thread_message_list(
        &self,
        message_refer: &MessageRefer,
    ) -> Result<ThreadMessageListResult> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_get_local_thread_message_list(
                &message_refer.to_raw(inputs),
                Some(crate::message_dispatch::receive_thread_message_list_result),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 删除消息
    /// - `message` 需要删除的消息
    /// - `server_extension` 服务器扩展字段
    /// - `only_delete_local` 是否只删除本地消息
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn delete_message(service: &MessageService, message: &Message, server_extension: Option<&str>, only_delete_local: bool) -> Result<()> {
    ///     service.delete_message(message, server_extension, only_delete_local).await
    /// }
    /// ```
    pub async fn delete_message(
        &self,
        message: &Message,
        server_extension: Option<&str>,
        only_delete_local: bool,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_delete_message(
                &message.to_raw(inputs),
                optional_view(server_extension),
                u8::from(only_delete_local),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 批量删除消息
    /// - `messages` 需要删除的消息列表
    /// - `server_extension` 服务器扩展字段
    /// - `only_delete_local` 是否只删除本地消息
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn delete_messages(service: &MessageService, messages: &[Message], server_extension: Option<&str>, only_delete_local: bool) -> Result<()> {
    ///     service.delete_messages(messages, server_extension, only_delete_local).await
    /// }
    /// ```
    pub async fn delete_messages(
        &self,
        messages: &[Message],
        server_extension: Option<&str>,
        only_delete_local: bool,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_delete_messages(
                sys::MessageList {
                    data: inputs.list(messages.iter().map(|item| item.to_raw(inputs)).collect()),
                    len: messages.len(),
                },
                optional_view(server_extension),
                u8::from(only_delete_local),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 清空历史消息
    /// - `option` 清空历史消息配置选项
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn clear_history_message(service: &MessageService, option: &ClearHistoryMessageOption) -> Result<()> {
    ///     service.clear_history_message(option).await
    /// }
    /// ```
    pub async fn clear_history_message(&self, option: &ClearHistoryMessageOption) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_clear_history_message(
                &option.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 清空本地消息
    /// - `params` 清空本地消息配置选项
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn clear_local_message(service: &MessageService, params: &ClearLocalMessageParams) -> Result<()> {
    ///     service.clear_local_message(params).await
    /// }
    /// ```
    pub async fn clear_local_message(&self, params: &ClearLocalMessageParams) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_clear_local_message(
                &params.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 更新消息本地扩展
    /// - `message` 要更新的消息
    /// - `local_extension` 本地扩展字段
    ///
    /// 成功时返回 `Message`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn update_message_local_extension(service: &MessageService, message: &Message, local_extension: &str) -> Result<Message> {
    ///     service.update_message_local_extension(message, local_extension).await
    /// }
    /// ```
    pub async fn update_message_local_extension(
        &self,
        message: &Message,
        local_extension: &str,
    ) -> Result<Message> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_update_message_local_extension(
                &message.to_raw(inputs),
                local_extension.into(),
                Some(crate::message_dispatch::receive_message),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 插入本地消息
    /// - `message` 要插入的消息
    /// - `conversation_id` 会话 ID
    /// - `sender_id` 发送者 ID, 传空表示当前用户
    /// - `create_time` 消息创建时间, 0 表示不覆盖消息时间
    ///
    /// 成功时返回 `Message`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn insert_message_to_local(service: &MessageService, message: &Message, conversation_id: &str, sender_id: &str, create_time: u64) -> Result<Message> {
    ///     service.insert_message_to_local(message, conversation_id, sender_id, create_time).await
    /// }
    /// ```
    pub async fn insert_message_to_local(
        &self,
        message: &Message,
        conversation_id: &str,
        sender_id: &str,
        create_time: u64,
    ) -> Result<Message> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_insert_message_to_local(
                &message.to_raw(inputs),
                conversation_id.into(),
                sender_id.into(),
                create_time,
                Some(crate::message_dispatch::receive_message),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 插入一条本地消息（扩展版本） 该接口支持更多的控制参数，如是否更新会话最后一条消息、是否计入未读。SDK 10.9.76 起支持。
    /// - `message` 需要插入的消息
    /// - `params` 插入参数 MessageInsertParams - conversationId: 会话 ID（必填） - senderId: 发送者账号（可选，默认当前用户） - createTime: 消息创建时间（可选，默认使用 NTP 时间） - lastMessageUpdateEnabled: 是否更新会话最后一条消息（默认 true） - unreadEnabled: 是否计入未读（可选，未设置时使用消息配置中的 unreadEnabled，发送方为当前用户时无效）
    ///
    /// 成功时返回 `Message`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn insert_message_to_local_ex(service: &MessageService, message: &Message, params: &MessageInsertParams) -> Result<Message> {
    ///     service.insert_message_to_local_ex(message, params).await
    /// }
    /// ```
    pub async fn insert_message_to_local_ex(
        &self,
        message: &Message,
        params: &MessageInsertParams,
    ) -> Result<Message> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_insert_message_to_local_ex(
                &message.to_raw(inputs),
                &params.to_raw(inputs),
                Some(crate::message_dispatch::receive_message),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 更新本地插入的消息。SDK 10.9.0 起支持。
    /// - `message` 需要更新的原始消息
    /// - `params` 需要更新的数据字段
    ///
    /// 成功时返回 `Message`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn update_local_message(service: &MessageService, message: &Message, params: &UpdateLocalMessageParams) -> Result<Message> {
    ///     service.update_local_message(message, params).await
    /// }
    /// ```
    pub async fn update_local_message(
        &self,
        message: &Message,
        params: &UpdateLocalMessageParams,
    ) -> Result<Message> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_update_local_message(
                &message.to_raw(inputs),
                &params.to_raw(inputs),
                Some(crate::message_dispatch::receive_message),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 文本翻译。SDK 10.9.75 起支持。
    /// - `params` 文本翻译相关选项参数 TextTranslateParams - text: 需要翻译的文本信息，最大长度5000字符，不能为空 - sourceLanguage: 输入文本对应的语言，如果不传或为空则默认为自动识别 ("auto") - targetLanguage: 文本翻译的目标语言，不能为空，示例："en"
    ///
    /// 成功时返回 `TextTranslationResult`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn translate_text(service: &MessageService, params: &TextTranslateParams) -> Result<TextTranslationResult> {
    ///     service.translate_text(params).await
    /// }
    /// ```
    pub async fn translate_text(
        &self,
        params: &TextTranslateParams,
    ) -> Result<TextTranslationResult> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_translate_text(
                &params.to_raw(inputs),
                Some(crate::message_dispatch::receive_text_translation_result),
                failure,
                user_data,
            )
        })
        .await
    }
}
