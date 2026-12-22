use crate::*;

// The SDK's listener copies keep the context alive through the last in-flight callback.
unsafe extern "C" fn drop_listener(context: *mut c_void) {
    native_callback::release::<ChatroomQueueListener>(context);
}

pub(crate) fn chatroom_queue_listener(user_data: *mut c_void) -> sys::ChatroomQueueListener {
    sys::ChatroomQueueListener {
        has_listener: Some(has_listener),
        on_chatroom_queue_offered: Some(on_chatroom_queue_offered),
        on_chatroom_queue_polled: Some(on_chatroom_queue_polled),
        on_chatroom_queue_dropped: Some(on_chatroom_queue_dropped),
        on_chatroom_queue_part_cleared: Some(on_chatroom_queue_part_cleared),
        on_chatroom_queue_batch_updated: Some(on_chatroom_queue_batch_updated),
        on_chatroom_queue_batch_offered: Some(on_chatroom_queue_batch_offered),
        release: Some(drop_listener),
        user_data,
    }
}

unsafe extern "C" fn has_listener(event: i32, context: *mut c_void) -> u8 {
    use sys::chatroom_queue_event::*;
    native_callback::interested(context, |l: &ChatroomQueueListener| match event {
        CHATROOM_QUEUE_OFFERED => l.on_chatroom_queue_offered.is_some(),
        CHATROOM_QUEUE_POLLED => l.on_chatroom_queue_polled.is_some(),
        CHATROOM_QUEUE_DROPPED => l.on_chatroom_queue_dropped.is_some(),
        CHATROOM_QUEUE_PART_CLEARED => l.on_chatroom_queue_part_cleared.is_some(),
        CHATROOM_QUEUE_BATCH_UPDATED => l.on_chatroom_queue_batch_updated.is_some(),
        CHATROOM_QUEUE_BATCH_OFFERED => l.on_chatroom_queue_batch_offered.is_some(),
        _ => false,
    }) as u8
}

unsafe extern "C" fn on_chatroom_queue_offered(
    element: sys::ChatroomQueueElement,
    context: *mut c_void,
) {
    native_callback::dispatch(context, |listener: &ChatroomQueueListener| {
        if let Some(handler) = &listener.on_chatroom_queue_offered {
            handler(&ChatroomQueueElement::from_raw(&element));
        }
    });
}

unsafe extern "C" fn on_chatroom_queue_polled(
    element: sys::ChatroomQueueElement,
    context: *mut c_void,
) {
    native_callback::dispatch(context, |listener: &ChatroomQueueListener| {
        if let Some(handler) = &listener.on_chatroom_queue_polled {
            handler(&ChatroomQueueElement::from_raw(&element));
        }
    });
}

unsafe extern "C" fn on_chatroom_queue_dropped(context: *mut c_void) {
    native_callback::dispatch(context, |listener: &ChatroomQueueListener| {
        if let Some(handler) = &listener.on_chatroom_queue_dropped {
            handler();
        }
    });
}

unsafe extern "C" fn on_chatroom_queue_part_cleared(
    key_values: sys::ChatroomQueueElementList,
    context: *mut c_void,
) {
    native_callback::dispatch(context, |listener: &ChatroomQueueListener| {
        if let Some(handler) = &listener.on_chatroom_queue_part_cleared {
            let key_values: Vec<ChatroomQueueElement> = slice(key_values.data, key_values.len)
                .iter()
                .map(|v| ChatroomQueueElement::from_raw(v))
                .collect();
            handler(&key_values);
        }
    });
}

unsafe extern "C" fn on_chatroom_queue_batch_updated(
    key_values: sys::ChatroomQueueElementList,
    context: *mut c_void,
) {
    native_callback::dispatch(context, |listener: &ChatroomQueueListener| {
        if let Some(handler) = &listener.on_chatroom_queue_batch_updated {
            let key_values: Vec<ChatroomQueueElement> = slice(key_values.data, key_values.len)
                .iter()
                .map(|v| ChatroomQueueElement::from_raw(v))
                .collect();
            handler(&key_values);
        }
    });
}

unsafe extern "C" fn on_chatroom_queue_batch_offered(
    key_values: sys::ChatroomQueueElementList,
    context: *mut c_void,
) {
    native_callback::dispatch(context, |listener: &ChatroomQueueListener| {
        if let Some(handler) = &listener.on_chatroom_queue_batch_offered {
            let key_values: Vec<ChatroomQueueElement> = slice(key_values.data, key_values.len)
                .iter()
                .map(|v| ChatroomQueueElement::from_raw(v))
                .collect();
            handler(&key_values);
        }
    });
}

unsafe extern "C" fn receive_chatroom_queue_element(
    value: *const sys::ChatroomQueueElement,
    user_data: *mut c_void,
) {
    request::result(user_data, value.as_ref(), |value| -> ChatroomQueueElement {
        ChatroomQueueElement::from_raw(value)
    });
}
unsafe extern "C" fn receive_chatroom_queue_element_list(
    value: *const sys::ChatroomQueueElementList,
    user_data: *mut c_void,
) {
    request::result(
        user_data,
        value.as_ref(),
        |value| -> Vec<ChatroomQueueElement> {
            slice(value.data, value.len)
                .iter()
                .map(|v| ChatroomQueueElement::from_raw(v))
                .collect()
        },
    );
}
impl ChatroomQueueService {
    /// 订阅 [`ChatroomQueueEvent`]。每次调用返回独立的有界事件流，丢弃流即退订。
    /// 客户端未初始化、实例失效或原生注册失败时返回错误。慢消费者处理见 [`EventStream`]。
    ///
    /// ```no_run
    /// use futures_util::StreamExt;
    /// use nim::{ChatroomQueueService, ChatroomQueueEvent, Result};
    ///
    /// async fn watch(service: &ChatroomQueueService, mut handle: impl FnMut(ChatroomQueueEvent)) -> Result<()> {
    ///     let mut events = service.subscribe()?;
    ///     while let Some(event) = events.next().await {
    ///         handle(event?);
    ///     }
    ///     Ok(())
    /// }
    /// ```
    pub fn subscribe(&self) -> Result<EventStream<ChatroomQueueEvent>> {
        let (tx, stream) = event_stream::channel();
        let subscription = self.subscribe_listener(ChatroomQueueListener::events(tx))?;
        Ok(stream.attach(subscription))
    }

    pub(crate) fn subscribe_listener(
        &self,
        listener: ChatroomQueueListener,
    ) -> Result<Subscription> {
        let cleanup = unsafe {
            chatroom_dispatch::register(
                self.0,
                listener,
                |id, user_data, handle| {
                    sys::nim_chatroom_queue_service_add_queue_listener(
                        id,
                        &chatroom_queue_listener(user_data),
                        handle,
                    )
                },
                sys::nim_chatroom_queue_service_remove_queue_listener,
                sys::nim_chatroom_queue_service_release_queue_listener,
            )?
        };
        Ok(Subscription::new(cleanup))
    }

    /// 初始化队列
    /// - `size` 初始化队列的长度，长度限制：0 至 1000 可以对现有队列做此操作，修改现有队列的长度上限；当前队列如果已经超过了新的限制，元素不会减少，但是新元素无法增加
    ///
    /// 成功时返回 `Ok(())`。实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn queue_init(service: &ChatroomQueueService, size: u32) -> Result<()> {
    ///     service.queue_init(size).await
    /// }
    /// ```
    pub async fn queue_init(&self, size: u32) -> Result<()> {
        request::run(Some(self.0), None, |failure, _, user_data| unsafe {
            sys::nim_chatroom_queue_service_queue_init(
                self.0,
                size,
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 清空队列，仅管理员/创建者可以操作
    ///
    /// 成功时返回 `Ok(())`。实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn queue_drop(service: &ChatroomQueueService) -> Result<()> {
    ///     service.queue_drop().await
    /// }
    /// ```
    pub async fn queue_drop(&self) -> Result<()> {
        request::run(Some(self.0), None, |failure, _, user_data| unsafe {
            sys::nim_chatroom_queue_service_queue_drop(
                self.0,
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 聊天室队列新增或更新元素
    /// - `params` 新增或更新元素的参数
    ///
    /// 成功时返回 `Ok(())`。实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn queue_offer(service: &ChatroomQueueService, params: &ChatroomQueueOfferParams) -> Result<()> {
    ///     service.queue_offer(params).await
    /// }
    /// ```
    pub async fn queue_offer(&self, params: &ChatroomQueueOfferParams) -> Result<()> {
        request::run(Some(self.0), None, |failure, _, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_chatroom_queue_service_queue_offer(
                self.0,
                &params.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 取出头元素或者指定的元素
    /// - `element_key` 元素的 key，如果为空，则取出头元素，仅管理员和创建者可以操作
    ///
    /// 成功时返回 `ChatroomQueueElement`。实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn queue_poll(service: &ChatroomQueueService, element_key: &str) -> Result<ChatroomQueueElement> {
    ///     service.queue_poll(element_key).await
    /// }
    /// ```
    pub async fn queue_poll(&self, element_key: &str) -> Result<ChatroomQueueElement> {
        request::run(Some(self.0), None, |failure, _, user_data| unsafe {
            sys::nim_chatroom_queue_service_queue_poll(
                self.0,
                element_key.into(),
                Some(receive_chatroom_queue_element),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 查看队头元素， 不删除
    ///
    /// 成功时返回 `ChatroomQueueElement`。实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn queue_peek(service: &ChatroomQueueService) -> Result<ChatroomQueueElement> {
    ///     service.queue_peek().await
    /// }
    /// ```
    pub async fn queue_peek(&self) -> Result<ChatroomQueueElement> {
        request::run(Some(self.0), None, |failure, _, user_data| unsafe {
            sys::nim_chatroom_queue_service_queue_peek(
                self.0,
                Some(receive_chatroom_queue_element),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 排序列出所有元素
    ///
    /// 成功时返回 `Vec<ChatroomQueueElement>`。实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn queue_list(service: &ChatroomQueueService) -> Result<Vec<ChatroomQueueElement>> {
    ///     service.queue_list().await
    /// }
    /// ```
    pub async fn queue_list(&self) -> Result<Vec<ChatroomQueueElement>> {
        request::run(Some(self.0), None, |failure, _, user_data| unsafe {
            sys::nim_chatroom_queue_service_queue_list(
                self.0,
                Some(receive_chatroom_queue_element_list),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 批量更新队列元素
    /// - `elements` 批量更新元素
    /// - `notification_enabled` 是否发送广播通知
    /// - `notification_extension` 本次操作生成的通知中的扩展字段，长度限制 2048 字节
    ///
    /// 成功时返回 `Vec<String>`。实例不存在返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn queue_batch_update(service: &ChatroomQueueService, elements: &[ChatroomQueueElement], notification_enabled: bool, notification_extension: &str) -> Result<Vec<String>> {
    ///     service.queue_batch_update(elements, notification_enabled, notification_extension).await
    /// }
    /// ```
    pub async fn queue_batch_update(
        &self,
        elements: &[ChatroomQueueElement],
        notification_enabled: bool,
        notification_extension: &str,
    ) -> Result<Vec<String>> {
        request::run(Some(self.0), None, |failure, _, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_chatroom_queue_service_queue_batch_update(
                self.0,
                sys::ChatroomQueueElementList {
                    data: inputs.list(elements.iter().map(|item| item.to_raw(inputs)).collect()),
                    len: elements.len(),
                },
                u8::from(notification_enabled),
                notification_extension.into(),
                Some(request::strings),
                failure,
                user_data,
            )
        })
        .await
    }
}
