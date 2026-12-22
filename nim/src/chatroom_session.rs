use crate::*;

// The SDK's listener copies keep the context alive through the last in-flight callback.
unsafe extern "C" fn drop_listener(context: *mut c_void) {
    native_callback::release::<ChatroomClientListener>(context);
}

pub(crate) fn chatroom_client_listener(user_data: *mut c_void) -> sys::ChatroomClientListener {
    sys::ChatroomClientListener {
        has_listener: Some(has_listener),
        on_chatroom_status: Some(on_chatroom_status),
        on_chatroom_entered: Some(on_chatroom_entered),
        on_chatroom_exited: Some(on_chatroom_exited),
        on_chatroom_kicked: Some(on_chatroom_kicked),
        release: Some(drop_listener),
        user_data,
    }
}

unsafe extern "C" fn has_listener(event: i32, context: *mut c_void) -> u8 {
    use sys::chatroom_client_event::*;
    native_callback::interested(context, |l: &ChatroomClientListener| match event {
        CHATROOM_STATUS => l.on_chatroom_status.is_some(),
        CHATROOM_ENTERED => l.on_chatroom_entered.is_some(),
        CHATROOM_EXITED => l.on_chatroom_exited.is_some(),
        CHATROOM_KICKED => l.on_chatroom_kicked.is_some(),
        _ => false,
    }) as u8
}

unsafe extern "C" fn on_chatroom_status(
    status: i32,
    error: *const sys::Error,
    context: *mut c_void,
) {
    native_callback::dispatch(context, |listener: &ChatroomClientListener| {
        if let Some(handler) = &listener.on_chatroom_status {
            let error: Option<Error> = error.as_ref().map(|v| error_from(v));
            handler(ChatroomStatus::from(status), error.as_ref());
        }
    });
}

unsafe extern "C" fn on_chatroom_entered(context: *mut c_void) {
    native_callback::dispatch(context, |listener: &ChatroomClientListener| {
        if let Some(handler) = &listener.on_chatroom_entered {
            handler();
        }
    });
}

unsafe extern "C" fn on_chatroom_exited(error: *const sys::Error, context: *mut c_void) {
    native_callback::dispatch(context, |listener: &ChatroomClientListener| {
        if let Some(handler) = &listener.on_chatroom_exited {
            let error: Option<Error> = error.as_ref().map(|v| error_from(v));
            handler(error.as_ref());
        }
    });
}

unsafe extern "C" fn on_chatroom_kicked(
    kicked_info: sys::ChatroomKickedInfo,
    context: *mut c_void,
) {
    native_callback::dispatch(context, |listener: &ChatroomClientListener| {
        if let Some(handler) = &listener.on_chatroom_kicked {
            handler(&ChatroomKickedInfo::from_raw(&kicked_info));
        }
    });
}

unsafe extern "C" fn receive_chatroom_enter_result(
    value: *const sys::ChatroomEnterResult,
    user_data: *mut c_void,
) {
    request::result(user_data, value.as_ref(), |value| -> ChatroomEnterResult {
        ChatroomEnterResult::from_raw(value)
    });
}
unsafe extern "C" fn on_get_chatroom_info(value: *const sys::ChatroomInfo, result: *mut c_void) {
    let value = &*value;
    *result.cast::<Option<ChatroomInfo>>() = Some(ChatroomInfo::from_raw(value));
}
impl ChatroomClient {
    /// 订阅 [`ChatroomClientEvent`]。每次调用返回独立的有界事件流，丢弃流即退订。
    /// 客户端未初始化、实例失效或原生注册失败时返回错误。慢消费者处理见 [`EventStream`]。
    ///
    /// ```no_run
    /// use futures_util::StreamExt;
    /// use nim::{ChatroomClient, ChatroomClientEvent, Result};
    ///
    /// async fn watch(service: &ChatroomClient, mut handle: impl FnMut(ChatroomClientEvent)) -> Result<()> {
    ///     let mut events = service.subscribe()?;
    ///     while let Some(event) = events.next().await {
    ///         handle(event?);
    ///     }
    ///     Ok(())
    /// }
    /// ```
    pub fn subscribe(&self) -> Result<EventStream<ChatroomClientEvent>> {
        let (tx, stream) = event_stream::channel();
        let subscription = self.subscribe_listener(ChatroomClientListener::events(tx))?;
        Ok(stream.attach(subscription))
    }

    pub(crate) fn subscribe_listener(
        &self,
        listener: ChatroomClientListener,
    ) -> Result<Subscription> {
        let cleanup = unsafe {
            chatroom_dispatch::register(
                self.0,
                listener,
                |id, user_data, handle| {
                    sys::nim_chatroom_client_add_chatroom_client_listener(
                        id,
                        &chatroom_client_listener(user_data),
                        handle,
                    )
                },
                sys::nim_chatroom_client_remove_chatroom_client_listener,
                sys::nim_chatroom_client_release_chatroom_client_listener,
            )?
        };
        Ok(Subscription::new(cleanup))
    }

    /// 重新设置 App key，您可以在不重新初始化的情况下切换 App key
    /// - `app_key` 新的 App key
    ///
    /// 成功时返回 `Ok(())`。实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// fn update_app_key(service: &ChatroomClient, app_key: &str) -> Result<()> {
    ///     service.update_app_key(app_key)
    /// }
    /// ```
    pub fn update_app_key(&self, app_key: &str) -> Result<()> {
        chatroom_client::with_instance(self.0, || {
            check(unsafe { sys::nim_chatroom_client_update_app_key(self.0, app_key.into()) })
        })
    }
    /// 进入聊天室。
    ///
    /// - `room_id` 聊天室 ID
    /// - `enter_params` 账号、认证参数和地址提供器。
    ///
    /// 重复进入和退出由 SDK 处理。SDK 丢弃完成回调或实例销毁时，未完成的请求报告取消。
    ///
    /// 成功时返回聊天室资料和本人在房间内的成员资料。实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn enter(service: &ChatroomClient, room_id: &str, enter_params: &ChatroomEnterParams) -> Result<ChatroomEnterResult> {
    ///     service.enter(room_id, enter_params).await
    /// }
    /// ```
    pub async fn enter(
        &self,
        room_id: &str,
        enter_params: &ChatroomEnterParams,
    ) -> Result<ChatroomEnterResult> {
        request::run(Some(self.0), None, |failure, _, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_chatroom_client_enter(
                self.0,
                room_id.into(),
                &enter_params.to_raw(inputs),
                Some(receive_chatroom_enter_result),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 退出聊天室。
    ///
    /// 重复进入和退出由 SDK 处理。SDK 丢弃完成回调或实例销毁时，未完成的请求报告取消。
    ///
    /// 成功时返回 `Ok(())`。实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// fn exit(service: &ChatroomClient) -> Result<()> {
    ///     service.exit()
    /// }
    /// ```
    pub fn exit(&self) -> Result<()> {
        chatroom_client::with_instance(self.0, || {
            check(unsafe { sys::nim_chatroom_client_exit(self.0) })
        })
    }
    /// 查询聊天室信息
    ///
    /// 成功时返回当前聊天室信息。实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// fn get_chatroom_info(service: &ChatroomClient) -> Result<ChatroomInfo> {
    ///     service.get_chatroom_info()
    /// }
    /// ```
    pub fn get_chatroom_info(&self) -> Result<ChatroomInfo> {
        chatroom_client::with_instance(self.0, || {
            let mut result: Option<ChatroomInfo> = None;
            check(unsafe {
                sys::nim_chatroom_client_get_chatroom_info(
                    self.0,
                    Some(on_get_chatroom_info),
                    ptr(&mut result),
                )
            })?;
            result.ok_or_else(|| Error::new(ErrorCode::Internal, "missing native result"))
        })
    }
}
