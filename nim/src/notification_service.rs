use crate::*;
use listener::{dispatch, Subscribers};
pub(crate) static LISTENERS: Subscribers<NotificationListener> = Subscribers::new();

pub(crate) fn notification_listener(user_data: *mut c_void) -> sys::NotificationListener {
    sys::NotificationListener {
        has_listener: Some(has_listener),
        on_receive_custom_notifications: Some(on_receive_custom_notifications),
        on_receive_broadcast_notifications: Some(on_receive_broadcast_notifications),
        release: Some(listener::release_registration_id),
        user_data,
    }
}

unsafe extern "C" fn has_listener(event: i32, user_data: *mut c_void) -> u8 {
    let registration_id = *user_data.cast::<u64>();
    use sys::notification_event::*;
    listener::interested(&LISTENERS, registration_id, |l| match event {
        RECEIVE_CUSTOM_NOTIFICATIONS => l.on_receive_custom_notifications.is_some(),
        RECEIVE_BROADCAST_NOTIFICATIONS => l.on_receive_broadcast_notifications.is_some(),
        _ => false,
    }) as u8
}

unsafe extern "C" fn on_receive_custom_notifications(
    custom_notification: sys::CustomNotificationList,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let custom_notification: Vec<CustomNotification> =
        slice(custom_notification.data, custom_notification.len)
            .iter()
            .map(|v| CustomNotification::from_raw(v))
            .collect();
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_receive_custom_notifications {
            f(&custom_notification);
        }
    });
}
unsafe extern "C" fn on_receive_broadcast_notifications(
    broadcast_notification: sys::BroadcastNotificationList,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let broadcast_notification: Vec<BroadcastNotification> =
        slice(broadcast_notification.data, broadcast_notification.len)
            .iter()
            .map(|v| BroadcastNotification::from_raw(v))
            .collect();
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_receive_broadcast_notifications {
            f(&broadcast_notification);
        }
    });
}
impl NotificationService {
    /// 订阅 [`NotificationEvent`]。每次调用返回独立的有界事件流，丢弃流即退订。
    /// 客户端未初始化、实例失效或原生注册失败时返回错误。慢消费者处理见 [`EventStream`]。
    ///
    /// ```no_run
    /// use futures_util::StreamExt;
    /// use nim::{NotificationService, NotificationEvent, Result};
    ///
    /// async fn watch(service: &NotificationService, mut handle: impl FnMut(NotificationEvent)) -> Result<()> {
    ///     let mut events = service.subscribe()?;
    ///     while let Some(event) = events.next().await {
    ///         handle(event?);
    ///     }
    ///     Ok(())
    /// }
    /// ```
    pub fn subscribe(&self) -> Result<EventStream<NotificationEvent>> {
        let (tx, stream) = event_stream::channel();
        let subscription = self.subscribe_listener(NotificationListener::events(tx))?;
        Ok(stream.attach(subscription))
    }

    pub(crate) fn subscribe_listener(
        &self,
        listener: NotificationListener,
    ) -> Result<Subscription> {
        unsafe {
            listener::subscribe_native(
                &LISTENERS,
                listener,
                notification_listener,
                sys::nim_notification_service_add_notification_listener,
                sys::nim_notification_service_remove_notification_listener,
                sys::nim_notification_service_release_notification_listener,
            )
        }
    }
    /// 发送自定义通知
    /// - `conversation_id` 会话 ID
    /// - `content` 通知内容
    /// - `params` 发送通知相关配置参数
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn send_custom_notification(service: &NotificationService, conversation_id: &str, content: &str, params: &SendCustomNotificationParams) -> Result<()> {
    ///     service.send_custom_notification(conversation_id, content, params).await
    /// }
    /// ```
    pub async fn send_custom_notification(
        &self,
        conversation_id: &str,
        content: &str,
        params: &SendCustomNotificationParams,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_notification_service_send_custom_notification(
                conversation_id.into(),
                content.into(),
                &params.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
}
