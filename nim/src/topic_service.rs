use crate::*;
use listener::{dispatch, Subscribers};
pub(crate) static LISTENERS: Subscribers<TopicListener> = Subscribers::new();

pub(crate) fn topic_listener(user_data: *mut c_void) -> sys::TopicListener {
    sys::TopicListener {
        has_listener: Some(has_listener),
        on_topic_added: Some(on_topic_added),
        on_topics_removed: Some(on_topics_removed),
        on_topic_updated: Some(on_topic_updated),
        release: Some(listener::release_registration_id),
        user_data,
    }
}

unsafe extern "C" fn has_listener(event: i32, user_data: *mut c_void) -> u8 {
    let registration_id = *user_data.cast::<u64>();
    use sys::topic_event::*;
    listener::interested(&LISTENERS, registration_id, |l| match event {
        TOPIC_ADDED => l.on_topic_added.is_some(),
        TOPICS_REMOVED => l.on_topics_removed.is_some(),
        TOPIC_UPDATED => l.on_topic_updated.is_some(),
        _ => false,
    }) as u8
}

unsafe extern "C" fn on_topic_added(topic: sys::Topic, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    let topic: Topic = Topic::from_raw(&topic);
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_topic_added {
            f(&topic);
        }
    });
}
unsafe extern "C" fn on_topics_removed(topic_refers: sys::TopicReferList, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    let topic_refers: Vec<TopicRefer> = slice(topic_refers.data, topic_refers.len)
        .iter()
        .map(|v| TopicRefer::from_raw(v))
        .collect();
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_topics_removed {
            f(&topic_refers);
        }
    });
}
unsafe extern "C" fn on_topic_updated(topic: sys::Topic, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    let topic: Topic = Topic::from_raw(&topic);
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_topic_updated {
            f(&topic);
        }
    });
}
unsafe extern "C" fn receive_topic(value: *const sys::Topic, user_data: *mut c_void) {
    request::result(user_data, value.as_ref(), |value| -> Topic {
        Topic::from_raw(value)
    });
}
unsafe extern "C" fn receive_topic_list_result(
    value: *const sys::TopicListResult,
    user_data: *mut c_void,
) {
    request::result(user_data, value.as_ref(), |value| -> TopicListResult {
        TopicListResult::from_raw(value)
    });
}
unsafe extern "C" fn receive_topic_message_list_result(
    value: *const sys::TopicMessageListResult,
    user_data: *mut c_void,
) {
    request::result(
        user_data,
        value.as_ref(),
        |value| -> TopicMessageListResult { TopicMessageListResult::from_raw(value) },
    );
}
impl TopicService {
    /// 订阅 [`TopicEvent`]。每次调用返回独立的有界事件流，丢弃流即退订。
    /// 客户端未初始化、实例失效或原生注册失败时返回错误。慢消费者处理见 [`EventStream`]。
    ///
    /// ```no_run
    /// use futures_util::StreamExt;
    /// use nim::{TopicService, TopicEvent, Result};
    ///
    /// async fn watch(service: &TopicService, mut handle: impl FnMut(TopicEvent)) -> Result<()> {
    ///     let mut events = service.subscribe()?;
    ///     while let Some(event) = events.next().await {
    ///         handle(event?);
    ///     }
    ///     Ok(())
    /// }
    /// ```
    pub fn subscribe(&self) -> Result<EventStream<TopicEvent>> {
        let (tx, stream) = event_stream::channel();
        let subscription = self.subscribe_listener(TopicListener::events(tx))?;
        Ok(stream.attach(subscription))
    }

    pub(crate) fn subscribe_listener(&self, listener: TopicListener) -> Result<Subscription> {
        unsafe {
            listener::subscribe_native(
                &LISTENERS,
                listener,
                topic_listener,
                sys::nim_topic_service_add_topic_listener,
                sys::nim_topic_service_remove_topic_listener,
                sys::nim_topic_service_release_topic_listener,
            )
        }
    }
    /// 批量移除 Topic
    /// - `params` 移除 Topic 参数，包含待移除的 Topic 列表
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn remove_topics(service: &TopicService, params: &RemoveTopicsParams) -> Result<()> {
    ///     service.remove_topics(params).await
    /// }
    /// ```
    pub async fn remove_topics(&self, params: &RemoveTopicsParams) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_topic_service_remove_topics(
                &params.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 更新 Topic
    /// - `params` 更新 Topic 参数，包含待更新的 Topic 及新的名称和服务端扩展
    ///
    /// 成功时返回 `Topic`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn update_topic(service: &TopicService, params: &UpdateTopicParams) -> Result<Topic> {
    ///     service.update_topic(params).await
    /// }
    /// ```
    pub async fn update_topic(&self, params: &UpdateTopicParams) -> Result<Topic> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_topic_service_update_topic(
                &params.to_raw(inputs),
                Some(receive_topic),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 发送 Topic 消息
    /// - `message` 要发送的消息
    /// - `conversation_id` 发送目标会话 ID
    /// - `topic` 目标话题。传入 `None` 时根据 `params.create_topic_params` 创建新话题。
    /// - `params` 发送参数，包含发送消息参数和可选的创建 Topic 参数
    /// - `progress` 可选的 SDK 线程进度回调，范围 0 至 100。传入 `None` 时不注册进度回调。
    ///
    /// 成功时返回 `SendMessageResult`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn send_topic_message(service: &TopicService, message: &Message, conversation_id: &str, topic: Option<&Topic>, params: &SendTopicMessageParams, progress: Option<ProgressCallback>) -> Result<SendMessageResult> {
    ///     service.send_topic_message(message, conversation_id, topic, params, progress).await
    /// }
    /// ```
    pub async fn send_topic_message(
        &self,
        message: &Message,
        conversation_id: &str,
        topic: Option<&Topic>,
        params: &SendTopicMessageParams,
        progress: Option<ProgressCallback>,
    ) -> Result<SendMessageResult> {
        request::run(None, progress, |failure, progress, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_topic_service_send_topic_message(
                &message.to_raw(inputs),
                conversation_id.into(),
                topic.map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
                &params.to_raw(inputs),
                Some(request::send_message_result),
                failure,
                progress,
                user_data,
            )
        })
        .await
    }
    /// 回复 Topic 消息
    /// - `message` 要发送的消息
    /// - `reply_message` 被回复的消息
    /// - `topic` 目标 Topic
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
    /// async fn reply_topic_message(service: &TopicService, message: &Message, reply_message: &Message, topic: &Topic, params: &SendMessageParams, progress: Option<ProgressCallback>) -> Result<SendMessageResult> {
    ///     service.reply_topic_message(message, reply_message, topic, params, progress).await
    /// }
    /// ```
    pub async fn reply_topic_message(
        &self,
        message: &Message,
        reply_message: &Message,
        topic: &Topic,
        params: &SendMessageParams,
        progress: Option<ProgressCallback>,
    ) -> Result<SendMessageResult> {
        request::run(None, progress, |failure, progress, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_topic_service_reply_topic_message(
                &message.to_raw(inputs),
                &reply_message.to_raw(inputs),
                &topic.to_raw(inputs),
                &params.to_raw(inputs),
                Some(request::send_message_result),
                failure,
                progress,
                user_data,
            )
        })
        .await
    }
    /// 通过 Topic 引用查询 Topic
    /// - `topic_refer` Topic 引用，包含会话 ID、Topic ID 和创建时间
    ///
    /// 成功时返回 `Topic`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_topic_by_refer(service: &TopicService, topic_refer: &TopicRefer) -> Result<Topic> {
    ///     service.get_topic_by_refer(topic_refer).await
    /// }
    /// ```
    pub async fn get_topic_by_refer(&self, topic_refer: &TopicRefer) -> Result<Topic> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_topic_service_get_topic_by_refer(
                &topic_refer.to_raw(inputs),
                Some(receive_topic),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 查询会话下 Topic 列表
    /// - `option` 查询选项，包含会话 ID、时间范围、分页参数和查询方向
    ///
    /// 成功时返回 `TopicListResult`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_topic_list_by_option(service: &TopicService, option: &TopicListOption) -> Result<TopicListResult> {
    ///     service.get_topic_list_by_option(option).await
    /// }
    /// ```
    pub async fn get_topic_list_by_option(
        &self,
        option: &TopicListOption,
    ) -> Result<TopicListResult> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_topic_service_get_topic_list_by_option(
                &option.to_raw(inputs),
                Some(receive_topic_list_result),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 查询 Topic 消息列表
    /// - `option` 查询选项，包含 Topic 对象、时间范围、锚点消息、分页参数和查询方向
    ///
    /// 成功时返回 `TopicMessageListResult`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_topic_message_list(service: &TopicService, option: &TopicMessageListOption) -> Result<TopicMessageListResult> {
    ///     service.get_topic_message_list(option).await
    /// }
    /// ```
    pub async fn get_topic_message_list(
        &self,
        option: &TopicMessageListOption,
    ) -> Result<TopicMessageListResult> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_topic_service_get_topic_message_list(
                &option.to_raw(inputs),
                Some(receive_topic_message_list_result),
                failure,
                user_data,
            )
        })
        .await
    }
}
