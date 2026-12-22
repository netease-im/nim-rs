use crate::*;
impl MessageService {
    /// pin 消息
    /// - `message` 要 pin 的消息
    /// - `server_extension` 扩展字段
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn pin_message(service: &MessageService, message: &Message, server_extension: Option<&str>) -> Result<()> {
    ///     service.pin_message(message, server_extension).await
    /// }
    /// ```
    pub async fn pin_message(
        &self,
        message: &Message,
        server_extension: Option<&str>,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_pin_message(
                &message.to_raw(inputs),
                optional_view(server_extension),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 取消 pin 消息
    /// - `message_refer` 要 unpin 的消息引用
    /// - `server_extension` 扩展字段
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn unpin_message(service: &MessageService, message_refer: &MessageRefer, server_extension: Option<&str>) -> Result<()> {
    ///     service.unpin_message(message_refer, server_extension).await
    /// }
    /// ```
    pub async fn unpin_message(
        &self,
        message_refer: &MessageRefer,
        server_extension: Option<&str>,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_unpin_message(
                &message_refer.to_raw(inputs),
                optional_view(server_extension),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 更新 pin 消息
    /// - `message` 要更新的 pin 消息
    /// - `server_extension` 扩展字段
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn update_pin_message(service: &MessageService, message: &Message, server_extension: Option<&str>) -> Result<()> {
    ///     service.update_pin_message(message, server_extension).await
    /// }
    /// ```
    pub async fn update_pin_message(
        &self,
        message: &Message,
        server_extension: Option<&str>,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_update_pin_message(
                &message.to_raw(inputs),
                optional_view(server_extension),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 获取 pin 消息列表
    /// - `conversation_id` 会话 ID
    ///
    /// 成功时返回 `Vec<MessagePin>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_pinned_message_list(service: &MessageService, conversation_id: &str) -> Result<Vec<MessagePin>> {
    ///     service.get_pinned_message_list(conversation_id).await
    /// }
    /// ```
    pub async fn get_pinned_message_list(&self, conversation_id: &str) -> Result<Vec<MessagePin>> {
        request::send(|failure, user_data| unsafe {
            sys::nim_message_service_get_pinned_message_list(
                conversation_id.into(),
                Some(crate::message_dispatch::receive_message_pin_list),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 添加快捷评论
    /// - `message` 要添加快捷评论的消息
    /// - `index` 快捷评论索引
    /// - `server_extension` 服务器扩展字段
    /// - `push_config` 推送配置
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn add_quick_comment(service: &MessageService, message: &Message, index: u64, server_extension: Option<&str>, push_config: &MessageQuickCommentPushConfig) -> Result<()> {
    ///     service.add_quick_comment(message, index, server_extension, push_config).await
    /// }
    /// ```
    pub async fn add_quick_comment(
        &self,
        message: &Message,
        index: u64,
        server_extension: Option<&str>,
        push_config: &MessageQuickCommentPushConfig,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_add_quick_comment(
                &message.to_raw(inputs),
                index,
                optional_view(server_extension),
                &push_config.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 移除快捷评论
    /// - `message_refer` 要移除快捷评论的消息引用
    /// - `index` 快捷评论索引
    /// - `server_extension` 服务器扩展字段
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn remove_quick_comment(service: &MessageService, message_refer: &MessageRefer, index: u32, server_extension: Option<&str>) -> Result<()> {
    ///     service.remove_quick_comment(message_refer, index, server_extension).await
    /// }
    /// ```
    pub async fn remove_quick_comment(
        &self,
        message_refer: &MessageRefer,
        index: u32,
        server_extension: Option<&str>,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_remove_quick_comment(
                &message_refer.to_raw(inputs),
                index,
                optional_view(server_extension),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 获取快捷评论列表
    /// - `messages` 要获取快捷评论的消息列表
    ///
    /// 成功时返回按消息客户端 ID 索引的快捷评论列表。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_quick_comment_list(service: &MessageService, messages: &[Message]) -> Result<std::collections::BTreeMap<String, Vec<MessageQuickComment>>> {
    ///     service.get_quick_comment_list(messages).await
    /// }
    /// ```
    pub async fn get_quick_comment_list(
        &self,
        messages: &[Message],
    ) -> Result<BTreeMap<String, Vec<MessageQuickComment>>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_get_quick_comment_list(
                sys::MessageList {
                    data: inputs.list(messages.iter().map(|item| item.to_raw(inputs)).collect()),
                    len: messages.len(),
                },
                Some(crate::message_dispatch::receive_string_message_quick_comment_list_map),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 添加收藏
    /// - `params` 添加收藏相关参数
    ///
    /// 成功时返回 `Collection`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn add_collection(service: &MessageService, params: &AddCollectionParams) -> Result<Collection> {
    ///     service.add_collection(params).await
    /// }
    /// ```
    pub async fn add_collection(&self, params: &AddCollectionParams) -> Result<Collection> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_add_collection(
                &params.to_raw(inputs),
                Some(crate::message_dispatch::receive_collection),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 移除收藏
    /// - `collections` 要移除的收藏列表
    ///
    /// 成功时返回 `u32`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn remove_collections(service: &MessageService, collections: &[Collection]) -> Result<u32> {
    ///     service.remove_collections(collections).await
    /// }
    /// ```
    pub async fn remove_collections(&self, collections: &[Collection]) -> Result<u32> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_remove_collections(
                sys::CollectionList {
                    data: inputs.list(collections.iter().map(|item| item.to_raw(inputs)).collect()),
                    len: collections.len(),
                },
                Some(request::count),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 更新收藏扩展字段
    /// - `collection` 要更新的收藏
    /// - `server_extension` 服务器扩展字段, 传空表示删除扩展字段
    ///
    /// 成功时返回 `Collection`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn update_collection_extension(service: &MessageService, collection: &Collection, server_extension: Option<&str>) -> Result<Collection> {
    ///     service.update_collection_extension(collection, server_extension).await
    /// }
    /// ```
    pub async fn update_collection_extension(
        &self,
        collection: &Collection,
        server_extension: Option<&str>,
    ) -> Result<Collection> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_update_collection_extension(
                &collection.to_raw(inputs),
                optional_view(server_extension),
                Some(crate::message_dispatch::receive_collection),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 分页获取收藏列表
    /// - `option` 获取收藏列表查询参数
    ///
    /// 成功时返回 `Vec<Collection>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_collection_list_by_option(service: &MessageService, option: &CollectionOption) -> Result<Vec<Collection>> {
    ///     service.get_collection_list_by_option(option).await
    /// }
    /// ```
    pub async fn get_collection_list_by_option(
        &self,
        option: &CollectionOption,
    ) -> Result<Vec<Collection>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_get_collection_list_by_option(
                &option.to_raw(inputs),
                Some(crate::message_dispatch::receive_collection_list),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 分页获取收藏列表
    /// - `option` 获取收藏列表查询参数
    ///
    /// 成功时返回 `CollectionListResult`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_collection_list_ex_by_option(service: &MessageService, option: &CollectionOption) -> Result<CollectionListResult> {
    ///     service.get_collection_list_ex_by_option(option).await
    /// }
    /// ```
    pub async fn get_collection_list_ex_by_option(
        &self,
        option: &CollectionOption,
    ) -> Result<CollectionListResult> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_get_collection_list_ex_by_option(
                &option.to_raw(inputs),
                Some(crate::message_dispatch::receive_collection_list_result),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 发送 P2P 消息已读回执
    /// - `message` 要发送已读回执的消息
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn send_p2p_message_receipt(service: &MessageService, message: &Message) -> Result<()> {
    ///     service.send_p2p_message_receipt(message).await
    /// }
    /// ```
    pub async fn send_p2p_message_receipt(&self, message: &Message) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_send_p2p_message_receipt(
                &message.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 查询 P2P 消息已读回执状态
    /// - `conversation_id` 会话 ID
    ///
    /// 成功时返回 `P2PMessageReadReceipt`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_p2p_message_receipt(service: &MessageService, conversation_id: &str) -> Result<P2PMessageReadReceipt> {
    ///     service.get_p2p_message_receipt(conversation_id).await
    /// }
    /// ```
    pub async fn get_p2p_message_receipt(
        &self,
        conversation_id: &str,
    ) -> Result<P2PMessageReadReceipt> {
        request::send(|failure, user_data| unsafe {
            sys::nim_message_service_get_p2p_message_receipt(
                conversation_id.into(),
                Some(crate::message_dispatch::receive_p2p_message_read_receipt),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 查询 P2P 消息对方是否已读
    /// - `message` 要查询的消息
    ///
    /// 成功时返回对端是否已读。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// fn is_peer_read(service: &MessageService, message: &Message) -> Result<bool> {
    ///     service.is_peer_read(message)
    /// }
    /// ```
    pub fn is_peer_read(&self, message: &Message) -> Result<bool> {
        with_service(|| {
            let mut result = 0;
            let inputs = &Inputs::default();
            check(unsafe {
                sys::nim_message_service_is_peer_read(&message.to_raw(inputs), &mut result)
            })?;
            Ok(result != 0)
        })
    }
    /// 发送群消息已读回执
    /// - `messages` 要发送已读回执的消息列表
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn send_team_message_receipts(service: &MessageService, messages: &[Message]) -> Result<()> {
    ///     service.send_team_message_receipts(messages).await
    /// }
    /// ```
    pub async fn send_team_message_receipts(&self, messages: &[Message]) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_send_team_message_receipts(
                sys::MessageList {
                    data: inputs.list(messages.iter().map(|item| item.to_raw(inputs)).collect()),
                    len: messages.len(),
                },
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 获取群消息已读回执状态
    /// - `messages` 要查询的消息列表
    ///
    /// 成功时返回 `Vec<TeamMessageReadReceipt>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_team_message_receipts(service: &MessageService, messages: &[Message]) -> Result<Vec<TeamMessageReadReceipt>> {
    ///     service.get_team_message_receipts(messages).await
    /// }
    /// ```
    pub async fn get_team_message_receipts(
        &self,
        messages: &[Message],
    ) -> Result<Vec<TeamMessageReadReceipt>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_get_team_message_receipts(
                sys::MessageList {
                    data: inputs.list(messages.iter().map(|item| item.to_raw(inputs)).collect()),
                    len: messages.len(),
                },
                Some(crate::message_dispatch::receive_team_message_read_receipt_list),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 获取群消息已读回执详情
    /// - `message` 要查询的消息
    /// - `member_account_ids` 指定的账号列表, 为空表示查询全部
    ///
    /// 成功时返回 `TeamMessageReadReceiptDetail`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_team_message_receipt_detail(service: &MessageService, message: &Message, member_account_ids: &std::collections::BTreeSet<String>) -> Result<TeamMessageReadReceiptDetail> {
    ///     service.get_team_message_receipt_detail(message, member_account_ids).await
    /// }
    /// ```
    pub async fn get_team_message_receipt_detail(
        &self,
        message: &Message,
        member_account_ids: &std::collections::BTreeSet<String>,
    ) -> Result<TeamMessageReadReceiptDetail> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_get_team_message_receipt_detail(
                &message.to_raw(inputs),
                sys::StringSet {
                    data: inputs.list(
                        member_account_ids
                            .iter()
                            .map(|item| item.as_str().into())
                            .collect(),
                    ),
                    len: member_account_ids.len(),
                },
                Some(crate::message_dispatch::receive_team_message_read_receipt_detail),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 语音转文字
    /// - `params` 语音转文字参数
    ///
    /// 成功时返回转换后的文本。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn voice_to_text(service: &MessageService, params: &VoiceToTextParams) -> Result<String> {
    ///     service.voice_to_text(params).await
    /// }
    /// ```
    pub async fn voice_to_text(&self, params: &VoiceToTextParams) -> Result<String> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_voice_to_text(
                &params.to_raw(inputs),
                Some(request::string),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 取消文件消息附件上传
    /// - `message` 要取消上传的文件消息
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn cancel_message_attachment_upload(service: &MessageService, message: &Message) -> Result<()> {
    ///     service.cancel_message_attachment_upload(message).await
    /// }
    /// ```
    pub async fn cancel_message_attachment_upload(&self, message: &Message) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_cancel_message_attachment_upload(
                &message.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 搜索云端消息
    /// - `params` 消息检索参数
    ///
    /// 成功时返回 `Vec<Message>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn search_cloud_messages(service: &MessageService, params: &MessageSearchParams) -> Result<Vec<Message>> {
    ///     service.search_cloud_messages(params).await
    /// }
    /// ```
    pub async fn search_cloud_messages(
        &self,
        params: &MessageSearchParams,
    ) -> Result<Vec<Message>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_search_cloud_messages(
                &params.to_raw(inputs),
                Some(crate::message_dispatch::receive_message_list),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 搜索云端消息。SDK 10.8.30 起支持。
    /// - `params` 消息检索参数
    ///
    /// 成功时返回 `MessageSearchResult`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn search_cloud_messages_ex(service: &MessageService, params: &MessageSearchExParams) -> Result<MessageSearchResult> {
    ///     service.search_cloud_messages_ex(params).await
    /// }
    /// ```
    pub async fn search_cloud_messages_ex(
        &self,
        params: &MessageSearchExParams,
    ) -> Result<MessageSearchResult> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_search_cloud_messages_ex(
                &params.to_raw(inputs),
                Some(crate::message_dispatch::receive_message_search_result),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 搜索本地消息
    /// - `params` 消息检索参数
    ///
    /// 成功时返回 `MessageSearchResult`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn search_local_messages(service: &MessageService, params: &MessageSearchExParams) -> Result<MessageSearchResult> {
    ///     service.search_local_messages(params).await
    /// }
    /// ```
    pub async fn search_local_messages(
        &self,
        params: &MessageSearchExParams,
    ) -> Result<MessageSearchResult> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_search_local_messages(
                &params.to_raw(inputs),
                Some(crate::message_dispatch::receive_message_search_result),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 停止流式输出。SDK 10.8.30 起支持。
    /// - `message` 需要停止输出的流式消息
    /// - `params` 确定停止输出的操作类型 MessageAIStreamStopParams
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn stop_ai_stream_message(service: &MessageService, message: &Message, params: &MessageAIStreamStopParams) -> Result<()> {
    ///     service.stop_ai_stream_message(message, params).await
    /// }
    /// ```
    pub async fn stop_ai_stream_message(
        &self,
        message: &Message,
        params: &MessageAIStreamStopParams,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_stop_ai_stream_message(
                &message.to_raw(inputs),
                &params.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 重新生成流式消息。SDK 10.8.30 起支持。
    /// - `message` 需要重新生成的流式消息
    /// - `params` 重新生成的操作类型 MessageAIRegenParams
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn regen_ai_message(service: &MessageService, message: &Message, params: &MessageAIRegenParams) -> Result<()> {
    ///     service.regen_ai_message(message, params).await
    /// }
    /// ```
    pub async fn regen_ai_message(
        &self,
        message: &Message,
        params: &MessageAIRegenParams,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_regen_ai_message(
                &message.to_raw(inputs),
                &params.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 清除漫游消息。SDK 10.9.30 起支持。
    /// - `conversation_ids` 会话 ID 列表
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn clear_roaming_message(service: &MessageService, conversation_ids: &[String]) -> Result<()> {
    ///     service.clear_roaming_message(conversation_ids).await
    /// }
    /// ```
    pub async fn clear_roaming_message(&self, conversation_ids: &[String]) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_message_service_clear_roaming_message(
                sys::StringList {
                    data: inputs.list(
                        conversation_ids
                            .iter()
                            .map(|item| item.as_str().into())
                            .collect(),
                    ),
                    len: conversation_ids.len(),
                },
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
}
