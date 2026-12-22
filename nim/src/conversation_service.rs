use crate::*;
use listener::Subscribers;
pub(crate) static LISTENERS: Subscribers<ConversationListener> = Subscribers::new();
impl ConversationService {
    /// 订阅 [`ConversationEvent`]。每次调用返回独立的有界事件流，丢弃流即退订。
    /// 客户端未初始化、实例失效或原生注册失败时返回错误。慢消费者处理见 [`EventStream`]。
    ///
    /// ```no_run
    /// use futures_util::StreamExt;
    /// use nim::{ConversationService, ConversationEvent, Result};
    ///
    /// async fn watch(service: &ConversationService, mut handle: impl FnMut(ConversationEvent)) -> Result<()> {
    ///     let mut events = service.subscribe()?;
    ///     while let Some(event) = events.next().await {
    ///         handle(event?);
    ///     }
    ///     Ok(())
    /// }
    /// ```
    pub fn subscribe(&self) -> Result<EventStream<ConversationEvent>> {
        let (tx, stream) = event_stream::channel();
        let subscription = self.subscribe_listener(ConversationListener::events(tx))?;
        Ok(stream.attach(subscription))
    }

    pub(crate) fn subscribe_listener(
        &self,
        listener: ConversationListener,
    ) -> Result<Subscription> {
        unsafe {
            listener::subscribe_native(
                &LISTENERS,
                listener,
                conversation_dispatch::conversation_listener,
                sys::nim_conversation_service_add_conversation_listener,
                sys::nim_conversation_service_remove_conversation_listener,
                sys::nim_conversation_service_release_conversation_listener,
            )
        }
    }
    /// 创建空会话
    /// - `conversation_id` 会话 ID
    ///
    /// 成功时返回 `Conversation`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn create_conversation(service: &ConversationService, conversation_id: &str) -> Result<Conversation> {
    ///     service.create_conversation(conversation_id).await
    /// }
    /// ```
    pub async fn create_conversation(&self, conversation_id: &str) -> Result<Conversation> {
        request::send(|failure, user_data| unsafe {
            sys::nim_conversation_service_create_conversation(
                conversation_id.into(),
                Some(crate::conversation_dispatch::receive_conversation),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 删除会话
    /// - `conversation_id` 会话 ID
    /// - `clear_message` 是否清除会话消息
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn delete_conversation(service: &ConversationService, conversation_id: &str, clear_message: bool) -> Result<()> {
    ///     service.delete_conversation(conversation_id, clear_message).await
    /// }
    /// ```
    pub async fn delete_conversation(
        &self,
        conversation_id: &str,
        clear_message: bool,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            sys::nim_conversation_service_delete_conversation(
                conversation_id.into(),
                u8::from(clear_message),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 批量删除会话
    /// - `conversation_ids` 会话ID列表
    /// - `clear_message` 是否清除会话消息
    ///
    /// 成功时返回 `Vec<ConversationOperationResult>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn delete_conversation_list_by_ids(service: &ConversationService, conversation_ids: &[String], clear_message: bool) -> Result<Vec<ConversationOperationResult>> {
    ///     service.delete_conversation_list_by_ids(conversation_ids, clear_message).await
    /// }
    /// ```
    pub async fn delete_conversation_list_by_ids(
        &self,
        conversation_ids: &[String],
        clear_message: bool,
    ) -> Result<Vec<ConversationOperationResult>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_conversation_service_delete_conversation_list_by_ids(
                sys::StringList {
                    data: inputs.list(
                        conversation_ids
                            .iter()
                            .map(|item| item.as_str().into())
                            .collect(),
                    ),
                    len: conversation_ids.len(),
                },
                u8::from(clear_message),
                Some(request::conversation_operation_result_list),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 置顶会话
    /// - `conversation_id` 会话 ID
    /// - `stick_top` 是否置顶
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn stick_top_conversation(service: &ConversationService, conversation_id: &str, stick_top: bool) -> Result<()> {
    ///     service.stick_top_conversation(conversation_id, stick_top).await
    /// }
    /// ```
    pub async fn stick_top_conversation(
        &self,
        conversation_id: &str,
        stick_top: bool,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            sys::nim_conversation_service_stick_top_conversation(
                conversation_id.into(),
                u8::from(stick_top),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 更新会话
    /// - `conversation_id` 会话 ID
    /// - `update_info` 更新参数
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn update_conversation(service: &ConversationService, conversation_id: &str, update_info: &ConversationUpdate) -> Result<()> {
    ///     service.update_conversation(conversation_id, update_info).await
    /// }
    /// ```
    pub async fn update_conversation(
        &self,
        conversation_id: &str,
        update_info: &ConversationUpdate,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_conversation_service_update_conversation(
                conversation_id.into(),
                &update_info.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 更新会话本地扩展
    /// - `conversation_id` 会话 ID
    /// - `local_extension` 本地扩展
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn update_conversation_local_extension(service: &ConversationService, conversation_id: &str, local_extension: &str) -> Result<()> {
    ///     service.update_conversation_local_extension(conversation_id, local_extension).await
    /// }
    /// ```
    pub async fn update_conversation_local_extension(
        &self,
        conversation_id: &str,
        local_extension: &str,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            sys::nim_conversation_service_update_conversation_local_extension(
                conversation_id.into(),
                local_extension.into(),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 获取会话
    /// - `conversation_id` 会话 ID
    ///
    /// 成功时返回 `Conversation`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_conversation(service: &ConversationService, conversation_id: &str) -> Result<Conversation> {
    ///     service.get_conversation(conversation_id).await
    /// }
    /// ```
    pub async fn get_conversation(&self, conversation_id: &str) -> Result<Conversation> {
        request::send(|failure, user_data| unsafe {
            sys::nim_conversation_service_get_conversation(
                conversation_id.into(),
                Some(crate::conversation_dispatch::receive_conversation),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 分页获取会话列表
    /// - `offset` 分页偏移, 首页传 0, 后续拉取采用上一次返还的 offset
    /// - `limit` 分页数量
    ///
    /// 成功时返回 `ConversationResult`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_conversation_list(service: &ConversationService, offset: u64, limit: u32) -> Result<ConversationResult> {
    ///     service.get_conversation_list(offset, limit).await
    /// }
    /// ```
    pub async fn get_conversation_list(
        &self,
        offset: u64,
        limit: u32,
    ) -> Result<ConversationResult> {
        request::send(|failure, user_data| unsafe {
            sys::nim_conversation_service_get_conversation_list(
                offset,
                limit,
                Some(crate::conversation_dispatch::receive_conversation_result),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 根据会话ID获取会话列表
    /// - `conversation_ids` 会话ID列表
    ///
    /// 成功时返回 `Vec<Conversation>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_conversation_list_by_ids(service: &ConversationService, conversation_ids: &[String]) -> Result<Vec<Conversation>> {
    ///     service.get_conversation_list_by_ids(conversation_ids).await
    /// }
    /// ```
    pub async fn get_conversation_list_by_ids(
        &self,
        conversation_ids: &[String],
    ) -> Result<Vec<Conversation>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_conversation_service_get_conversation_list_by_ids(
                sys::StringList {
                    data: inputs.list(
                        conversation_ids
                            .iter()
                            .map(|item| item.as_str().into())
                            .collect(),
                    ),
                    len: conversation_ids.len(),
                },
                Some(crate::conversation_dispatch::receive_conversation_list),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 根据条件筛选分页获取会话列表
    /// - `offset` 分页偏移, 首页传 0, 后续拉取采用上一次返还的 offset
    /// - `limit` 分页数量
    /// - `option` 查询参数
    ///
    /// 成功时返回 `ConversationResult`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_conversation_list_by_option(service: &ConversationService, offset: u64, limit: u32, option: &ConversationOption) -> Result<ConversationResult> {
    ///     service.get_conversation_list_by_option(offset, limit, option).await
    /// }
    /// ```
    pub async fn get_conversation_list_by_option(
        &self,
        offset: u64,
        limit: u32,
        option: &ConversationOption,
    ) -> Result<ConversationResult> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_conversation_service_get_conversation_list_by_option(
                offset,
                limit,
                &option.to_raw(inputs),
                Some(crate::conversation_dispatch::receive_conversation_result),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 获取会话未读总数
    ///
    /// 成功时返回会话未读总数。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// fn get_total_unread_count(service: &ConversationService) -> Result<u32> {
    ///     service.get_total_unread_count()
    /// }
    /// ```
    pub fn get_total_unread_count(&self) -> Result<u32> {
        with_service(|| {
            let mut result = 0;
            check(unsafe { sys::nim_conversation_service_get_total_unread_count(&mut result) })?;
            Ok(result)
        })
    }
    /// 根据会话 ID 列表获取未读总数
    /// - `conversation_ids` 会话 ID 列表
    ///
    /// 成功时返回 `u32`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_unread_count_by_ids(service: &ConversationService, conversation_ids: &[String]) -> Result<u32> {
    ///     service.get_unread_count_by_ids(conversation_ids).await
    /// }
    /// ```
    pub async fn get_unread_count_by_ids(&self, conversation_ids: &[String]) -> Result<u32> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_conversation_service_get_unread_count_by_ids(
                sys::StringList {
                    data: inputs.list(
                        conversation_ids
                            .iter()
                            .map(|item| item.as_str().into())
                            .collect(),
                    ),
                    len: conversation_ids.len(),
                },
                Some(request::count),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 根据过滤条件获取会话未读总数
    /// - `filter` 过滤条件
    ///
    /// 成功时返回 `u32`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_unread_count_by_filter(service: &ConversationService, filter: &ConversationFilter) -> Result<u32> {
    ///     service.get_unread_count_by_filter(filter).await
    /// }
    /// ```
    pub async fn get_unread_count_by_filter(&self, filter: &ConversationFilter) -> Result<u32> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_conversation_service_get_unread_count_by_filter(
                &filter.to_raw(inputs),
                Some(request::count),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 清除会话总未读数
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn clear_total_unread_count(service: &ConversationService) -> Result<()> {
    ///     service.clear_total_unread_count().await
    /// }
    /// ```
    pub async fn clear_total_unread_count(&self) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            sys::nim_conversation_service_clear_total_unread_count(
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 根据会话 ID 列表清除会话未读数
    /// - `conversation_ids` 会话 ID 列表
    ///
    /// 成功时返回 `Vec<ConversationOperationResult>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn clear_unread_count_by_ids(service: &ConversationService, conversation_ids: &[String]) -> Result<Vec<ConversationOperationResult>> {
    ///     service.clear_unread_count_by_ids(conversation_ids).await
    /// }
    /// ```
    pub async fn clear_unread_count_by_ids(
        &self,
        conversation_ids: &[String],
    ) -> Result<Vec<ConversationOperationResult>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_conversation_service_clear_unread_count_by_ids(
                sys::StringList {
                    data: inputs.list(
                        conversation_ids
                            .iter()
                            .map(|item| item.as_str().into())
                            .collect(),
                    ),
                    len: conversation_ids.len(),
                },
                Some(request::conversation_operation_result_list),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 根据会话类型清除会话未读数
    /// - `conversation_types` conversation types。
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn clear_unread_count_by_types(service: &ConversationService, conversation_types: &[ConversationType]) -> Result<()> {
    ///     service.clear_unread_count_by_types(conversation_types).await
    /// }
    /// ```
    pub async fn clear_unread_count_by_types(
        &self,
        conversation_types: &[ConversationType],
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_conversation_service_clear_unread_count_by_types(
                sys::ConversationTypeList {
                    data: inputs.list(
                        conversation_types
                            .iter()
                            .map(|item| i32::from(*item))
                            .collect(),
                    ),
                    len: conversation_types.len(),
                },
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 根据会话分组清除会话未读数
    /// - `group_id` 会话分组 ID
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn clear_unread_count_by_group_id(service: &ConversationService, group_id: &str) -> Result<()> {
    ///     service.clear_unread_count_by_group_id(group_id).await
    /// }
    /// ```
    pub async fn clear_unread_count_by_group_id(&self, group_id: &str) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            sys::nim_conversation_service_clear_unread_count_by_group_id(
                group_id.into(),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 订阅指定过滤条件的会话未读数
    /// - `filter` 过滤条件
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// fn subscribe_unread_count_by_filter(service: &ConversationService, filter: &ConversationFilter) -> Result<()> {
    ///     service.subscribe_unread_count_by_filter(filter)
    /// }
    /// ```
    pub fn subscribe_unread_count_by_filter(&self, filter: &ConversationFilter) -> Result<()> {
        with_service(|| {
            let inputs = &Inputs::default();
            check(unsafe {
                sys::nim_conversation_service_subscribe_unread_count_by_filter(
                    &filter.to_raw(inputs),
                )
            })
        })
    }
    /// 取消订阅指定过滤条件的会话未读数
    /// - `filter` 过滤条件
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// fn unsubscribe_unread_count_by_filter(service: &ConversationService, filter: &ConversationFilter) -> Result<()> {
    ///     service.unsubscribe_unread_count_by_filter(filter)
    /// }
    /// ```
    pub fn unsubscribe_unread_count_by_filter(&self, filter: &ConversationFilter) -> Result<()> {
        with_service(|| {
            let inputs = &Inputs::default();
            check(unsafe {
                sys::nim_conversation_service_unsubscribe_unread_count_by_filter(
                    &filter.to_raw(inputs),
                )
            })
        })
    }
    /// 标记会话已读时间戳
    /// - `conversation_id` 要标记的会话 ID
    ///
    /// 成功时返回 `i64`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn mark_conversation_read(service: &ConversationService, conversation_id: &str) -> Result<i64> {
    ///     service.mark_conversation_read(conversation_id).await
    /// }
    /// ```
    pub async fn mark_conversation_read(&self, conversation_id: &str) -> Result<i64> {
        request::send(|failure, user_data| unsafe {
            sys::nim_conversation_service_mark_conversation_read(
                conversation_id.into(),
                Some(request::timestamp),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 获取会话已读时间戳
    /// - `conversation_id` 要获取的会话 ID
    ///
    /// 成功时返回 `i64`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_conversation_read_time(service: &ConversationService, conversation_id: &str) -> Result<i64> {
    ///     service.get_conversation_read_time(conversation_id).await
    /// }
    /// ```
    pub async fn get_conversation_read_time(&self, conversation_id: &str) -> Result<i64> {
        request::send(|failure, user_data| unsafe {
            sys::nim_conversation_service_get_conversation_read_time(
                conversation_id.into(),
                Some(request::timestamp),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 获取置顶会话列表。SDK 10.9.0 起支持。
    ///
    /// 成功时返回 `Vec<Conversation>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_stick_top_conversation_list(service: &ConversationService) -> Result<Vec<Conversation>> {
    ///     service.get_stick_top_conversation_list().await
    /// }
    /// ```
    pub async fn get_stick_top_conversation_list(&self) -> Result<Vec<Conversation>> {
        request::send(|failure, user_data| unsafe {
            sys::nim_conversation_service_get_stick_top_conversation_list(
                Some(crate::conversation_dispatch::receive_conversation_list),
                failure,
                user_data,
            )
        })
        .await
    }
}
