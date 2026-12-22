use crate::*;
impl ChatroomService {
    /// 订阅 [`ChatroomEvent`]。每次调用返回独立的有界事件流，丢弃流即退订。
    /// 客户端未初始化、实例失效或原生注册失败时返回错误。慢消费者处理见 [`EventStream`]。
    ///
    /// ```no_run
    /// use futures_util::StreamExt;
    /// use nim::{ChatroomService, ChatroomEvent, Result};
    ///
    /// async fn watch(service: &ChatroomService, mut handle: impl FnMut(ChatroomEvent)) -> Result<()> {
    ///     let mut events = service.subscribe()?;
    ///     while let Some(event) = events.next().await {
    ///         handle(event?);
    ///     }
    ///     Ok(())
    /// }
    /// ```
    pub fn subscribe(&self) -> Result<EventStream<ChatroomEvent>> {
        let (tx, stream) = event_stream::channel();
        let subscription = self.subscribe_listener(ChatroomListener::events(tx))?;
        Ok(stream.attach(subscription))
    }

    pub(crate) fn subscribe_listener(&self, listener: ChatroomListener) -> Result<Subscription> {
        let cleanup = unsafe {
            chatroom_dispatch::register(
                self.0,
                listener,
                |id, user_data, handle| {
                    sys::nim_chatroom_service_add_chatroom_listener(
                        id,
                        &chatroom_dispatch::chatroom_listener(user_data),
                        handle,
                    )
                },
                sys::nim_chatroom_service_remove_chatroom_listener,
                sys::nim_chatroom_service_release_chatroom_listener,
            )?
        };
        Ok(Subscription::new(cleanup))
    }

    /// 发送消息
    /// - `message` 需要发送的消息体。聊天室只透传已编码的话单，话单附件的 `raw` 为空时返回 191004。
    /// - `params` 发送消息相关配置参数
    /// - `progress` 可选的 SDK 线程进度回调，范围 0 至 100。传入 `None` 时不注册进度回调。
    ///
    /// 成功时返回 `SendChatroomMessageResult`。实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn send_text(service: &ChatroomService) -> Result<SendChatroomMessageResult> {
    ///     let message = ChatroomMessage::text("hello")?;
    ///     service.send_message(&message, &Default::default(), None).await
    /// }
    /// ```
    pub async fn send_message(
        &self,
        message: &ChatroomMessage,
        params: &SendChatroomMessageParams,
        progress: Option<ProgressCallback>,
    ) -> Result<SendChatroomMessageResult> {
        request::run(
            Some(self.0),
            progress,
            |failure, progress, user_data| unsafe {
                let inputs = &Inputs::default();
                sys::nim_chatroom_service_send_message(
                    self.0,
                    &message.to_raw(inputs),
                    &params.to_raw(inputs),
                    Some(crate::chatroom_dispatch::receive_send_chatroom_message_result),
                    failure,
                    progress,
                    user_data,
                )
            },
        )
        .await
    }
    /// 取消文件消息附件上传
    /// - `message` 填写上传任务对应的 `message_client_id` 和 `message_type`（图片、音频、视频或文件），`attachment` 可为 `None`。
    ///
    /// 成功时返回 `Ok(())`。实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn cancel_message_attachment_upload(service: &ChatroomService, message: &ChatroomMessage) -> Result<()> {
    ///     service.cancel_message_attachment_upload(message).await
    /// }
    /// ```
    pub async fn cancel_message_attachment_upload(&self, message: &ChatroomMessage) -> Result<()> {
        request::run(Some(self.0), None, |failure, _, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_chatroom_service_cancel_message_attachment_upload(
                self.0,
                &message.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 分页获取聊天室成员列表
    /// - `query_option` 查询选项
    ///
    /// 成功时返回 `ChatroomMemberListResult`。实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_member_list_by_option(service: &ChatroomService, query_option: &ChatroomMemberQueryOption) -> Result<ChatroomMemberListResult> {
    ///     service.get_member_list_by_option(query_option).await
    /// }
    /// ```
    pub async fn get_member_list_by_option(
        &self,
        query_option: &ChatroomMemberQueryOption,
    ) -> Result<ChatroomMemberListResult> {
        request::run(Some(self.0), None, |failure, _, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_chatroom_service_get_member_list_by_option(
                self.0,
                &query_option.to_raw(inputs),
                Some(crate::chatroom_dispatch::receive_chatroom_member_list_result),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 查询历史消息
    /// - `option` 查询选项
    ///
    /// 成功时返回 `Vec<ChatroomMessage>`。实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_message_list(service: &ChatroomService, option: &ChatroomMessageListOption) -> Result<Vec<ChatroomMessage>> {
    ///     service.get_message_list(option).await
    /// }
    /// ```
    pub async fn get_message_list(
        &self,
        option: &ChatroomMessageListOption,
    ) -> Result<Vec<ChatroomMessage>> {
        request::run(Some(self.0), None, |failure, _, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_chatroom_service_get_message_list(
                self.0,
                &option.to_raw(inputs),
                Some(crate::chatroom_dispatch::receive_chatroom_message_list),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 更新聊天室成员角色
    /// - `account_id` 聊天室成员 id
    /// - `upadate_params` 更新参数
    ///
    /// 成功时返回 `Ok(())`。实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn update_member_role(service: &ChatroomService, account_id: &str, upadate_params: &ChatroomMemberRoleUpdateParams) -> Result<()> {
    ///     service.update_member_role(account_id, upadate_params).await
    /// }
    /// ```
    pub async fn update_member_role(
        &self,
        account_id: &str,
        upadate_params: &ChatroomMemberRoleUpdateParams,
    ) -> Result<()> {
        request::run(Some(self.0), None, |failure, _, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_chatroom_service_update_member_role(
                self.0,
                account_id.into(),
                &upadate_params.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 设置聊天室成员黑名单状态
    /// - `account_id` 聊天室成员 id
    /// - `blocked` 黑名单状态
    /// - `notification_extension` 通知扩展字段
    ///
    /// 成功时返回 `Ok(())`。实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn set_member_blocked_status(service: &ChatroomService, account_id: &str, blocked: bool, notification_extension: &str) -> Result<()> {
    ///     service.set_member_blocked_status(account_id, blocked, notification_extension).await
    /// }
    /// ```
    pub async fn set_member_blocked_status(
        &self,
        account_id: &str,
        blocked: bool,
        notification_extension: &str,
    ) -> Result<()> {
        request::run(Some(self.0), None, |failure, _, user_data| unsafe {
            sys::nim_chatroom_service_set_member_blocked_status(
                self.0,
                account_id.into(),
                u8::from(blocked),
                notification_extension.into(),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 设置聊天室成员禁言状态
    /// - `account_id` 聊天室成员 id
    /// - `chat_banned` 禁言状态
    /// - `notification_extension` 通知扩展字段
    ///
    /// 成功时返回 `Ok(())`。实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn set_member_chat_banned_status(service: &ChatroomService, account_id: &str, chat_banned: bool, notification_extension: &str) -> Result<()> {
    ///     service.set_member_chat_banned_status(account_id, chat_banned, notification_extension).await
    /// }
    /// ```
    pub async fn set_member_chat_banned_status(
        &self,
        account_id: &str,
        chat_banned: bool,
        notification_extension: &str,
    ) -> Result<()> {
        request::run(Some(self.0), None, |failure, _, user_data| unsafe {
            sys::nim_chatroom_service_set_member_chat_banned_status(
                self.0,
                account_id.into(),
                u8::from(chat_banned),
                notification_extension.into(),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 设置聊天室成员临时禁言状态
    /// - `account_id` 聊天室成员 id
    /// - `temp_chat_banned_duration` 临时禁言时长, 单位秒, 0 表示取消临时禁言
    /// - `notification_enabled` 是否发送通知
    /// - `notification_extension` 通知扩展字段
    ///
    /// 成功时返回 `Ok(())`。实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn set_member_temp_chat_banned(service: &ChatroomService, account_id: &str, temp_chat_banned_duration: u64, notification_enabled: bool, notification_extension: &str) -> Result<()> {
    ///     service.set_member_temp_chat_banned(account_id, temp_chat_banned_duration, notification_enabled, notification_extension).await
    /// }
    /// ```
    pub async fn set_member_temp_chat_banned(
        &self,
        account_id: &str,
        temp_chat_banned_duration: u64,
        notification_enabled: bool,
        notification_extension: &str,
    ) -> Result<()> {
        request::run(Some(self.0), None, |failure, _, user_data| unsafe {
            sys::nim_chatroom_service_set_member_temp_chat_banned(
                self.0,
                account_id.into(),
                temp_chat_banned_duration,
                u8::from(notification_enabled),
                notification_extension.into(),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 更新聊天室信息
    /// - `update_params` 更新参数
    /// - `antispam_config` 反垃圾配置
    ///
    /// 成功时返回 `Ok(())`。实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn update_chatroom_info(service: &ChatroomService, update_params: &ChatroomUpdateParams, antispam_config: &AntispamConfig) -> Result<()> {
    ///     service.update_chatroom_info(update_params, antispam_config).await
    /// }
    /// ```
    pub async fn update_chatroom_info(
        &self,
        update_params: &ChatroomUpdateParams,
        antispam_config: &AntispamConfig,
    ) -> Result<()> {
        request::run(Some(self.0), None, |failure, _, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_chatroom_service_update_chatroom_info(
                self.0,
                &update_params.to_raw(inputs),
                &antispam_config.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 更新自己在聊天室的成员信息
    /// - `update_params` 更新参数
    /// - `antispam_config` 反垃圾配置
    ///
    /// 成功时返回 `Ok(())`。实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn update_self_member_info(service: &ChatroomService, update_params: &ChatroomSelfMemberUpdateParams, antispam_config: &AntispamConfig) -> Result<()> {
    ///     service.update_self_member_info(update_params, antispam_config).await
    /// }
    /// ```
    pub async fn update_self_member_info(
        &self,
        update_params: &ChatroomSelfMemberUpdateParams,
        antispam_config: &AntispamConfig,
    ) -> Result<()> {
        request::run(Some(self.0), None, |failure, _, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_chatroom_service_update_self_member_info(
                self.0,
                &update_params.to_raw(inputs),
                &antispam_config.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 根据账号列表查询成员信息
    /// - `account_ids` 账号列表
    ///
    /// 成功时返回 `Vec<ChatroomMember>`。实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_member_by_ids(service: &ChatroomService, account_ids: &[String]) -> Result<Vec<ChatroomMember>> {
    ///     service.get_member_by_ids(account_ids).await
    /// }
    /// ```
    pub async fn get_member_by_ids(&self, account_ids: &[String]) -> Result<Vec<ChatroomMember>> {
        request::run(Some(self.0), None, |failure, _, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_chatroom_service_get_member_by_ids(
                self.0,
                sys::StringList {
                    data: inputs.list(
                        account_ids
                            .iter()
                            .map(|item| item.as_str().into())
                            .collect(),
                    ),
                    len: account_ids.len(),
                },
                Some(crate::chatroom_dispatch::receive_chatroom_member_list),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 踢出聊天室成员
    /// - `account_id` 聊天室成员 id
    /// - `notification_extension` 通知扩展字段
    ///
    /// 成功时返回 `Ok(())`。实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn kick_member(service: &ChatroomService, account_id: &str, notification_extension: &str) -> Result<()> {
    ///     service.kick_member(account_id, notification_extension).await
    /// }
    /// ```
    pub async fn kick_member(&self, account_id: &str, notification_extension: &str) -> Result<()> {
        request::run(Some(self.0), None, |failure, _, user_data| unsafe {
            sys::nim_chatroom_service_kick_member(
                self.0,
                account_id.into(),
                notification_extension.into(),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 按聊天室标签临时禁言
    /// - `params` 设置标签禁言的参数
    ///
    /// 成功时返回 `Ok(())`。实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn set_temp_chat_banned_by_tag(service: &ChatroomService, params: &ChatroomTagTempChatBannedParams) -> Result<()> {
    ///     service.set_temp_chat_banned_by_tag(params).await
    /// }
    /// ```
    pub async fn set_temp_chat_banned_by_tag(
        &self,
        params: &ChatroomTagTempChatBannedParams,
    ) -> Result<()> {
        request::run(Some(self.0), None, |failure, _, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_chatroom_service_set_temp_chat_banned_by_tag(
                self.0,
                &params.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 根据标签查询成员列表
    /// - `option` 查询成员列表的参数
    ///
    /// 成功时返回 `ChatroomMemberListResult`。实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_member_list_by_tag(service: &ChatroomService, option: &ChatroomTagMemberOption) -> Result<ChatroomMemberListResult> {
    ///     service.get_member_list_by_tag(option).await
    /// }
    /// ```
    pub async fn get_member_list_by_tag(
        &self,
        option: &ChatroomTagMemberOption,
    ) -> Result<ChatroomMemberListResult> {
        request::run(Some(self.0), None, |failure, _, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_chatroom_service_get_member_list_by_tag(
                self.0,
                &option.to_raw(inputs),
                Some(crate::chatroom_dispatch::receive_chatroom_member_list_result),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 查询某个标签下的成员人数
    /// - `tag` 标签
    ///
    /// 成功时返回 `u64`。实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_member_count_by_tag(service: &ChatroomService, tag: &str) -> Result<u64> {
    ///     service.get_member_count_by_tag(tag).await
    /// }
    /// ```
    pub async fn get_member_count_by_tag(&self, tag: &str) -> Result<u64> {
        request::run(Some(self.0), None, |failure, _, user_data| unsafe {
            sys::nim_chatroom_service_get_member_count_by_tag(
                self.0,
                tag.into(),
                Some(request::count64),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 更新坐标信息
    /// - `location_config` 坐标信息
    ///
    /// 成功时返回 `Ok(())`。实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn update_chatroom_location_info(service: &ChatroomService, location_config: &ChatroomLocationConfig) -> Result<()> {
    ///     service.update_chatroom_location_info(location_config).await
    /// }
    /// ```
    pub async fn update_chatroom_location_info(
        &self,
        location_config: &ChatroomLocationConfig,
    ) -> Result<()> {
        request::run(Some(self.0), None, |failure, _, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_chatroom_service_update_chatroom_location_info(
                self.0,
                &location_config.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 更新聊天室 tag 信息
    /// - `update_params` tag 更新的参数
    ///
    /// 成功时返回 `Ok(())`。实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn update_chatroom_tags(service: &ChatroomService, update_params: &ChatroomTagsUpdateParams) -> Result<()> {
    ///     service.update_chatroom_tags(update_params).await
    /// }
    /// ```
    pub async fn update_chatroom_tags(
        &self,
        update_params: &ChatroomTagsUpdateParams,
    ) -> Result<()> {
        request::run(Some(self.0), None, |failure, _, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_chatroom_service_update_chatroom_tags(
                self.0,
                &update_params.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 根据标签查询消息列表
    /// - `message_option` 查询参数
    ///
    /// 成功时返回 `Vec<ChatroomMessage>`。实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_message_list_by_tag(service: &ChatroomService, message_option: &ChatroomTagMessageOption) -> Result<Vec<ChatroomMessage>> {
    ///     service.get_message_list_by_tag(message_option).await
    /// }
    /// ```
    pub async fn get_message_list_by_tag(
        &self,
        message_option: &ChatroomTagMessageOption,
    ) -> Result<Vec<ChatroomMessage>> {
        request::run(Some(self.0), None, |failure, _, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_chatroom_service_get_message_list_by_tag(
                self.0,
                &message_option.to_raw(inputs),
                Some(crate::chatroom_dispatch::receive_chatroom_message_list),
                failure,
                user_data,
            )
        })
        .await
    }
}
