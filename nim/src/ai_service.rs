use crate::*;
use listener::{dispatch, Subscribers};
pub(crate) static LISTENERS: Subscribers<AIListener> = Subscribers::new();

pub(crate) fn ai_listener(user_data: *mut c_void) -> sys::AIListener {
    sys::AIListener {
        has_listener: Some(has_listener),
        on_proxy_ai_model_call: Some(on_proxy_ai_model_call),
        on_proxy_ai_model_stream_call: Some(on_proxy_ai_model_stream_call),
        release: Some(listener::release_registration_id),
        user_data,
    }
}

unsafe extern "C" fn has_listener(event: i32, user_data: *mut c_void) -> u8 {
    let registration_id = *user_data.cast::<u64>();
    use sys::ai_event::*;
    listener::interested(&LISTENERS, registration_id, |l| {
        !l.sender.is_closed()
            && match event {
                PROXY_AI_MODEL_CALL => true,
                PROXY_AI_MODEL_STREAM_CALL => l.streaming,
                _ => false,
            }
    }) as u8
}

unsafe extern "C" fn on_proxy_ai_model_call(
    response: sys::AIModelCallResult,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    // SAFETY: the bridge owns the ID and payload until synchronous dispatch returns.
    let id = slice(response.request_id.data, response.request_id.len);
    dispatch(&LISTENERS, registration_id, |l| {
        l.send_with(id, || {
            AIEvent::ProxyAIModelCall(AIModelCallResult::from_raw(&response))
        });
    });
}

unsafe extern "C" fn on_proxy_ai_model_stream_call(
    response: sys::AIModelStreamCallResult,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    // SAFETY: the bridge owns the ID and payload until synchronous dispatch returns.
    let id = slice(response.request_id.data, response.request_id.len);
    dispatch(&LISTENERS, registration_id, |l| {
        if l.streaming {
            l.send_with(id, || {
                AIEvent::ProxyAIModelStreamCall(AIModelStreamCallResult::from_raw(&response))
            });
        }
    });
}
unsafe extern "C" fn receive_ai_user_shared_ptr_list(
    value: *const sys::AIUserSharedPtrList,
    user_data: *mut c_void,
) {
    request::result(user_data, value.as_ref(), |value| -> Vec<Option<AIUser>> {
        slice(value.data, value.len)
            .iter()
            .map(|v| v.as_ref().map(|v| AIUser::from_raw(v)))
            .collect()
    });
}
unsafe extern "C" fn receive_create_user_ai_bot_result(
    value: *const sys::CreateUserAIBotResult,
    user_data: *mut c_void,
) {
    request::result(
        user_data,
        value.as_ref(),
        |value| -> CreateUserAIBotResult { CreateUserAIBotResult::from_raw(value) },
    );
}
unsafe extern "C" fn receive_get_user_ai_bot_list_result(
    value: *const sys::GetUserAIBotListResult,
    user_data: *mut c_void,
) {
    request::result(
        user_data,
        value.as_ref(),
        |value| -> GetUserAIBotListResult { GetUserAIBotListResult::from_raw(value) },
    );
}
unsafe extern "C" fn receive_user_ai_bot(value: *const sys::UserAIBot, user_data: *mut c_void) {
    request::result(user_data, value.as_ref(), |value| -> UserAIBot {
        UserAIBot::from_raw(value)
    });
}
unsafe extern "C" fn receive_refresh_user_ai_bot_token_result(
    value: *const sys::RefreshUserAIBotTokenResult,
    user_data: *mut c_void,
) {
    request::result(
        user_data,
        value.as_ref(),
        |value| -> RefreshUserAIBotTokenResult { RefreshUserAIBotTokenResult::from_raw(value) },
    );
}
impl AIService {
    /// 订阅 [`AIEvent`]。每次调用返回独立的有界事件流，丢弃流即退订。
    /// 客户端未初始化、实例失效或原生注册失败时返回错误。慢消费者处理见 [`EventStream`]。
    ///
    /// ```no_run
    /// use futures_util::StreamExt;
    /// use nim::{AIService, AIEvent, Result};
    ///
    /// async fn watch(service: &AIService, mut handle: impl FnMut(AIEvent)) -> Result<()> {
    ///     let mut events = service.subscribe()?;
    ///     while let Some(event) = events.next().await {
    ///         handle(event?);
    ///     }
    ///     Ok(())
    /// }
    /// ```
    pub fn subscribe(&self) -> Result<EventStream<AIEvent>> {
        let (tx, stream) = event_stream::channel();
        let subscription = self.subscribe_listener(AIListener::events(tx))?;
        Ok(stream.attach(subscription))
    }

    pub(crate) fn subscribe_listener(&self, listener: AIListener) -> Result<Subscription> {
        unsafe {
            listener::subscribe_native(
                &LISTENERS,
                listener,
                ai_listener,
                sys::nim_ai_service_add_ai_listener,
                sys::nim_ai_service_remove_ai_listener,
                sys::nim_ai_service_release_ai_listener,
            )
        }
    }
    /// 获取 AI 数字人列表
    ///
    /// 成功时返回 `Vec<Option<AIUser>>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_ai_user_list(service: &AIService) -> Result<Vec<Option<AIUser>>> {
    ///     service.get_ai_user_list().await
    /// }
    /// ```
    pub async fn get_ai_user_list(&self) -> Result<Vec<Option<AIUser>>> {
        request::send(|failure, user_data| unsafe {
            sys::nim_ai_service_get_ai_user_list(
                Some(receive_ai_user_shared_ptr_list),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 提交普通大模型请求并等待本次请求的最终回复。请求 ID 由 SDK 生成。
    /// 提交失败、响应错误或 SDK 关闭时返回错误。可在应用层对等待设置超时。
    /// 丢弃 Future 停止本地等待，不撤销已提交的请求。
    ///
    /// ```no_run
    /// use nim::{AIModelCallResult, AIService, ProxyAIModelCallParams, Result};
    ///
    /// async fn ask(service: &AIService, params: &ProxyAIModelCallParams) -> Result<AIModelCallResult> {
    ///     service.proxy_ai_model_call(params).await
    /// }
    /// ```
    pub async fn proxy_ai_model_call(
        &self,
        params: &ProxyAIModelCallParams,
    ) -> Result<AIModelCallResult> {
        let request_id = uuid::Uuid::new_v4().to_string();
        let (events, _subscription) = self.submit_model_call(params, &request_id, false).await?;
        ai_request::final_response(events).await
    }

    /// 提交大模型流式请求（SDK 10.8.30 起支持），返回只含本次请求分片的流。
    /// 提交失败时直接返回错误，后续错误由流返回。参见 [`AIResponseStream`]。
    ///
    /// ```no_run
    /// use futures_util::StreamExt;
    /// use nim::{AIService, ProxyAIModelCallParams, Result};
    ///
    /// async fn ask(service: &AIService, params: &ProxyAIModelCallParams) -> Result<()> {
    ///     let mut replies = service.proxy_ai_model_stream_call(params).await?;
    ///     while let Some(chunk) = replies.next().await {
    ///         if let Some(content) = chunk?.content {
    ///             print!("{}", content.last_chunk.content);
    ///         }
    ///     }
    ///     Ok(())
    /// }
    /// ```
    pub async fn proxy_ai_model_stream_call(
        &self,
        params: &ProxyAIModelCallParams,
    ) -> Result<AIResponseStream> {
        let request_id = uuid::Uuid::new_v4().to_string();
        let events = self.submit_model_call(params, &request_id, true).await?;
        let stop = AIModelStreamCallStopParams {
            account_id: params.account_id.clone(),
            request_id,
        };
        Ok(AIResponseStream::new(stop, events))
    }

    async fn submit_model_call(
        &self,
        params: &ProxyAIModelCallParams,
        request_id: &str,
        streaming: bool,
    ) -> Result<(EventStream<AIEvent>, Subscription)> {
        // The response can arrive before the submission acknowledgement.
        let (listener, events) = ai_request::response_channel(request_id, streaming);
        let subscription = self.subscribe_listener(listener)?;
        ai_request::send(Some(request_id), |failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_ai_service_proxy_ai_model_call(
                &params.to_raw(inputs, request_id, streaming),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await?;
        Ok((events, subscription))
    }

    /// 停止流式输出。SDK 10.8.30 起支持。
    /// - `params` 停止流式输出参数
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn stop_ai_model_stream_call(service: &AIService, params: &AIModelStreamCallStopParams) -> Result<()> {
    ///     service.stop_ai_model_stream_call(params).await
    /// }
    /// ```
    pub async fn stop_ai_model_stream_call(
        &self,
        params: &AIModelStreamCallStopParams,
    ) -> Result<()> {
        ai_request::stop(params, false).await
    }
    /// 创建用户级 AI Bot 账号
    /// - `params` 创建参数
    ///
    /// 成功时返回 `CreateUserAIBotResult`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn create_user_ai_bot(service: &AIService, params: &CreateUserAIBotParams) -> Result<CreateUserAIBotResult> {
    ///     service.create_user_ai_bot(params).await
    /// }
    /// ```
    pub async fn create_user_ai_bot(
        &self,
        params: &CreateUserAIBotParams,
    ) -> Result<CreateUserAIBotResult> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_ai_service_create_user_ai_bot(
                &params.to_raw(inputs),
                Some(receive_create_user_ai_bot_result),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 分页查询当前用户名下的用户级 AI Bot 账号列表
    /// - `params` 查询参数
    ///
    /// 成功时返回 `GetUserAIBotListResult`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_user_ai_bot_list(service: &AIService, params: &GetUserAIBotListParams) -> Result<GetUserAIBotListResult> {
    ///     service.get_user_ai_bot_list(params).await
    /// }
    /// ```
    pub async fn get_user_ai_bot_list(
        &self,
        params: &GetUserAIBotListParams,
    ) -> Result<GetUserAIBotListResult> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_ai_service_get_user_ai_bot_list(
                &params.to_raw(inputs),
                Some(receive_get_user_ai_bot_list_result),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 查询当前用户名下指定用户级 AI Bot 账号的完整信息
    /// - `params` 查询参数
    ///
    /// 成功时返回 `UserAIBot`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_user_ai_bot(service: &AIService, params: &GetUserAIBotParams) -> Result<UserAIBot> {
    ///     service.get_user_ai_bot(params).await
    /// }
    /// ```
    pub async fn get_user_ai_bot(&self, params: &GetUserAIBotParams) -> Result<UserAIBot> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_ai_service_get_user_ai_bot(
                &params.to_raw(inputs),
                Some(receive_user_ai_bot),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 更新当前用户名下的指定用户级 AI Bot 账号信息
    /// - `params` 更新参数
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn update_user_ai_bot(service: &AIService, params: &UpdateUserAIBotParams) -> Result<()> {
    ///     service.update_user_ai_bot(params).await
    /// }
    /// ```
    pub async fn update_user_ai_bot(&self, params: &UpdateUserAIBotParams) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_ai_service_update_user_ai_bot(
                &params.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 删除当前用户名下的指定用户级 AI Bot 账号
    /// - `params` 删除参数
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn delete_user_ai_bot(service: &AIService, params: &DeleteUserAIBotParams) -> Result<()> {
    ///     service.delete_user_ai_bot(params).await
    /// }
    /// ```
    pub async fn delete_user_ai_bot(&self, params: &DeleteUserAIBotParams) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_ai_service_delete_user_ai_bot(
                &params.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 刷新指定用户级 AI Bot 账号的登录密钥
    /// - `params` 刷新参数
    ///
    /// 成功时返回 `RefreshUserAIBotTokenResult`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn refresh_user_ai_bot_token(service: &AIService, params: &RefreshUserAIBotTokenParams) -> Result<RefreshUserAIBotTokenResult> {
    ///     service.refresh_user_ai_bot_token(params).await
    /// }
    /// ```
    pub async fn refresh_user_ai_bot_token(
        &self,
        params: &RefreshUserAIBotTokenParams,
    ) -> Result<RefreshUserAIBotTokenResult> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_ai_service_refresh_user_ai_bot_token(
                &params.to_raw(inputs),
                Some(receive_refresh_user_ai_bot_token_result),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 通过二维码绑定用户级 AI Bot
    /// - `params` 绑定参数
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn bind_user_ai_bot_to_qr_code(service: &AIService, params: &BindUserAIBotToQrCodeParams) -> Result<()> {
    ///     service.bind_user_ai_bot_to_qr_code(params).await
    /// }
    /// ```
    pub async fn bind_user_ai_bot_to_qr_code(
        &self,
        params: &BindUserAIBotToQrCodeParams,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_ai_service_bind_user_ai_bot_to_qr_code(
                &params.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overflow_disables_conversion_but_preserves_stop_registration() {
        let id = listener::next_id();
        let (listener, _stream) = ai_request::response_channel("a", true);
        let _guard = listener::subscribe(&LISTENERS, id, listener);
        let context = std::ptr::from_ref(&id).cast_mut().cast();
        // SAFETY: id and the borrowed strings live through each callback.
        unsafe {
            assert_eq!(
                has_listener(sys::ai_event::PROXY_AI_MODEL_STREAM_CALL, context),
                1
            );
            assert_eq!(has_listener(sys::ai_event::PROXY_AI_MODEL_CALL, context), 1);
            assert_eq!(has_listener(-1, context), 0);
            for _ in 0..257 {
                on_proxy_ai_model_stream_call(
                    sys::AIModelStreamCallResult {
                        code: 200,
                        account_id: "bot".into(),
                        request_id: "a".into(),
                        content: std::ptr::null(),
                        ai_rags: std::ptr::null(),
                        timestamp: 0,
                    },
                    context,
                );
            }
            assert_eq!(
                has_listener(sys::ai_event::PROXY_AI_MODEL_STREAM_CALL, context),
                0
            );
            assert_eq!(has_listener(sys::ai_event::PROXY_AI_MODEL_CALL, context), 0);
        }
        assert!(LISTENERS.contains(|l| l.request_id.as_deref() == Some("a")));
    }
}
