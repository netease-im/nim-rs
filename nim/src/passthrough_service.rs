use crate::*;

pub(crate) static LISTENERS: listener::Subscribers<PassthroughListener> =
    listener::Subscribers::new();

impl ProxyRequest {
    fn raw(&self) -> sys::ProxyRequest {
        sys::ProxyRequest {
            path: self.path.as_str().into(),
            method: self.method as i32,
            zone: optional_view(self.zone.as_deref()),
            header: optional_view(self.header.as_deref()),
            body: optional_view(self.body.as_deref()),
        }
    }
}

impl PassthroughService {
    /// 登录后，按 `request` 的目标和 HTTP 方法通过云信服务器发起代理请求，成功时返回响应头和响应体。
    /// 无效的请求头、路径或请求体可能返回参数错误（191004）。客户端未初始化返回 191001，
    /// 在 SDK 回调中发起请求返回 190002，关闭客户端可能取消等待（191002）。
    /// 丢弃 Future 只放弃接收结果，已提交的请求仍可能送达目标。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::{PassthroughService, ProxyRequest};
    ///
    /// async fn health(service: &PassthroughService) -> nim::Result<String> {
    ///     let request = ProxyRequest { path: "/health".into(), ..Default::default() };
    ///     let response = service.http_proxy(request).await?;
    ///     Ok(response.body)
    /// }
    /// ```
    pub async fn http_proxy(&self, request: ProxyRequest) -> Result<ProxyResponse> {
        request::send(|failure, user_data| unsafe {
            sys::nim_passthrough_service_http_proxy(
                &request.raw(),
                Some(receive_proxy_response),
                failure,
                user_data,
            )
        })
        .await
    }

    /// 订阅 [`PassthroughEvent`]。每次调用返回独立的有界事件流，丢弃流即退订。
    /// 客户端未初始化、实例失效或原生注册失败时返回错误。慢消费者处理见 [`EventStream`]。
    ///
    /// ```no_run
    /// use futures_util::StreamExt;
    /// use nim::{PassthroughService, PassthroughEvent, Result};
    ///
    /// async fn watch(service: &PassthroughService, mut handle: impl FnMut(PassthroughEvent)) -> Result<()> {
    ///     let mut events = service.subscribe()?;
    ///     while let Some(event) = events.next().await {
    ///         handle(event?);
    ///     }
    ///     Ok(())
    /// }
    /// ```
    pub fn subscribe(&self) -> Result<EventStream<PassthroughEvent>> {
        let (tx, stream) = event_stream::channel();
        let subscription = self.subscribe_listener(PassthroughListener::events(tx))?;
        Ok(stream.attach(subscription))
    }

    pub(crate) fn subscribe_listener(&self, listener: PassthroughListener) -> Result<Subscription> {
        unsafe {
            listener::subscribe_native(
                &LISTENERS,
                listener,
                passthrough_listener,
                sys::nim_passthrough_service_add_passthrough_listener,
                sys::nim_passthrough_service_remove_passthrough_listener,
                sys::nim_passthrough_service_release_passthrough_listener,
            )
        }
    }
}

unsafe extern "C" fn receive_proxy_response(
    response: *const sys::ProxyResponse,
    user_data: *mut c_void,
) {
    request::complete(user_data, || {
        let response = response
            .as_ref()
            .ok_or_else(|| Error::new(ErrorCode::Internal, "missing proxy response"))?;
        Ok(ProxyResponse {
            header: text(response.header),
            body: text(response.body),
        })
    });
}

pub(crate) fn passthrough_listener(user_data: *mut c_void) -> sys::PassthroughListener {
    sys::PassthroughListener {
        has_listener: Some(has_listener),
        on_proxy_notify: Some(on_proxy_notify),
        release: Some(listener::release_registration_id),
        user_data,
    }
}

unsafe extern "C" fn has_listener(event: i32, user_data: *mut c_void) -> u8 {
    let registration_id = *user_data.cast::<u64>();
    use sys::passthrough_event::*;
    listener::interested(&LISTENERS, registration_id, |l| match event {
        PROXY_NOTIFY => l.on_proxy_notify.is_some(),
        _ => false,
    }) as u8
}

unsafe extern "C" fn on_proxy_notify(notify: &sys::ProxyNotify, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    let value = ProxyNotify {
        from_account_id: text(notify.from_account_id),
        body: text(notify.body),
        time: notify.time,
    };
    listener::dispatch(&LISTENERS, registration_id, |listener| {
        if let Some(f) = &listener.on_proxy_notify {
            f(&value);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn request_keeps_missing_and_empty_strings_distinct() {
        let request = ProxyRequest {
            path: "/health".into(),
            zone: Some(String::new()),
            header: Some("{}".into()),
            ..Default::default()
        };
        let raw = request.raw();
        assert_eq!(raw.method, 1);
        assert_eq!(unsafe { text(raw.path) }, "/health");
        assert!(!raw.zone.data.is_null());
        assert_eq!(raw.zone.len, 0);
        assert_eq!(unsafe { text(raw.header) }, "{}");
        assert!(raw.body.data.is_null());
    }

    #[test]
    fn notifications_preserve_timestamps_and_respect_subscription_lifetime() {
        let (tx, rx) = mpsc::channel();
        let registration_id = listener::next_id();
        let subscription = listener::subscribe(
            &LISTENERS,
            registration_id,
            PassthroughListener {
                on_proxy_notify: Some(Box::new(move |notify| tx.send(notify.clone()).unwrap())),
            },
        );
        let notify = sys::ProxyNotify {
            from_account_id: "alice".into(),
            body: "updated".into(),
            time: 1_710_000_000_000,
        };
        unsafe {
            on_proxy_notify(
                &notify,
                std::ptr::from_ref(&listener::next_id()).cast_mut().cast(),
            );
            on_proxy_notify(
                &notify,
                std::ptr::from_ref(&registration_id).cast_mut().cast(),
            );
        }
        drop(subscription);
        unsafe {
            on_proxy_notify(
                &notify,
                std::ptr::from_ref(&registration_id).cast_mut().cast(),
            )
        };
        let received = rx.try_recv().unwrap();
        assert_eq!(received.from_account_id, "alice");
        assert_eq!(received.body, "updated");
        assert_eq!(received.time, notify.time);
        assert!(rx.try_recv().is_err());
    }
}
