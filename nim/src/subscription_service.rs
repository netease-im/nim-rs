use crate::*;

pub(crate) static LISTENERS: listener::Subscribers<SubscribeListener> =
    listener::Subscribers::new();

fn account_views(accounts: &[String]) -> Vec<sys::StringView> {
    accounts.iter().map(|s| s.as_str().into()).collect()
}

impl SubscriptionService {
    /// 登录后按 `option` 订阅在线和自定义状态。订阅是单向的，总人数上限为 3000。
    /// 建议先调用 [`Self::subscribe`] 并保留返回的订阅句柄。返回未成功订阅的账号，空列表表示全部成功。
    /// 整体失败返回错误。未登录返回 190002，账号或时长无效返回 191004。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::{SubscribeUserStatusOption, SubscriptionService};
    ///
    /// async fn watch(service: &SubscriptionService) -> nim::Result<bool> {
    ///     let option = SubscribeUserStatusOption {
    ///         account_ids: vec!["alice".into()],
    ///         immediate_sync: true,
    ///         ..Default::default()
    ///     };
    ///     let failed = service.subscribe_user_status(option).await?;
    ///     Ok(failed.is_empty())
    /// }
    /// ```
    pub async fn subscribe_user_status(
        &self,
        option: SubscribeUserStatusOption,
    ) -> Result<Vec<String>> {
        request::send(|failure, user_data| unsafe {
            let ids = account_views(&option.account_ids);
            let raw = sys::SubscribeUserStatusOption {
                account_ids: ids.as_slice().into(),
                duration: option.duration,
                immediate_sync: u8::from(option.immediate_sync),
            };
            sys::nim_subscription_service_subscribe_user_status(
                &raw,
                Some(request::strings),
                failure,
                user_data,
            )
        })
        .await
    }

    /// 登录后取消 `option` 中的账号订阅。**空列表会取消全部订阅**。不移除本地监听。
    /// 返回未能取消的账号，空列表表示全部成功。整体失败返回错误。
    /// 未登录返回 190002，账号为空字符串或数量超过 99 返回 191004。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::{SubscriptionService, UnsubscribeUserStatusOption};
    ///
    /// async fn stop(service: &SubscriptionService) -> nim::Result<Vec<String>> {
    ///     let option = UnsubscribeUserStatusOption { account_ids: vec!["alice".into()] };
    ///     service.unsubscribe_user_status(option).await
    /// }
    /// ```
    pub async fn unsubscribe_user_status(
        &self,
        option: UnsubscribeUserStatusOption,
    ) -> Result<Vec<String>> {
        request::send(|failure, user_data| unsafe {
            let ids = account_views(&option.account_ids);
            let raw = sys::UnsubscribeUserStatusOption {
                account_ids: ids.as_slice().into(),
            };
            sys::nim_subscription_service_unsubscribe_user_status(
                &raw,
                Some(request::strings),
                failure,
                user_data,
            )
        })
        .await
    }

    /// 登录后按 `params` 发布自定义状态。成功返回事件 ID、服务端 ID 和发布时间。
    /// 未登录返回 190002，状态值、扩展信息或有效期不合法时返回 191004。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::{CustomUserStatusParams, SubscriptionService};
    ///
    /// async fn away(service: &SubscriptionService) -> nim::Result<String> {
    ///     let params = CustomUserStatusParams {
    ///         status_type: 10001,
    ///         extension: Some("away".into()),
    ///         ..Default::default()
    ///     };
    ///     let result = service.publish_custom_user_status(params).await?;
    ///     Ok(result.unique_id)
    /// }
    /// ```
    pub async fn publish_custom_user_status(
        &self,
        params: CustomUserStatusParams,
    ) -> Result<CustomUserStatusPublishResult> {
        request::send(|failure, user_data| unsafe {
            let raw = sys::CustomUserStatusParams {
                status_type: params.status_type,
                duration: params.duration,
                extension: optional_view(params.extension.as_deref()),
                online_only: u8::from(params.online_only),
                multi_sync: u8::from(params.multi_sync),
            };
            sys::nim_subscription_service_publish_custom_user_status(
                &raw,
                Some(receive_custom_user_status_published),
                failure,
                user_data,
            )
        })
        .await
    }

    /// 登录后查询 `account_ids` 中已订阅的账号及订阅时长。传空切片查询全部。
    /// 建议每批查询至多 100 个账号，避免原生 SDK 分页重复。未登录返回 190002，
    /// 包含空账号或一次传入超过 3000 个账号返回 191004。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::SubscriptionService;
    ///
    /// async fn count(service: &SubscriptionService) -> nim::Result<usize> {
    ///     let records = service.query_user_status_subscriptions(&[]).await?;
    ///     Ok(records.len())
    /// }
    /// ```
    pub async fn query_user_status_subscriptions(
        &self,
        account_ids: &[String],
    ) -> Result<Vec<UserStatusSubscribeResult>> {
        request::send(|failure, user_data| unsafe {
            let ids = account_views(account_ids);
            sys::nim_subscription_service_query_user_status_subscriptions(
                ids.as_slice().into(),
                Some(receive_user_status_subscriptions),
                failure,
                user_data,
            )
        })
        .await
    }

    /// 订阅 [`SubscribeEvent`]。每次调用返回独立的有界事件流，丢弃流即退订。
    /// 客户端未初始化、实例失效或原生注册失败时返回错误。慢消费者处理见 [`EventStream`]。
    ///
    /// ```no_run
    /// use futures_util::StreamExt;
    /// use nim::{SubscriptionService, SubscribeEvent, Result};
    ///
    /// async fn watch(service: &SubscriptionService, mut handle: impl FnMut(SubscribeEvent)) -> Result<()> {
    ///     let mut events = service.subscribe()?;
    ///     while let Some(event) = events.next().await {
    ///         handle(event?);
    ///     }
    ///     Ok(())
    /// }
    /// ```
    pub fn subscribe(&self) -> Result<EventStream<SubscribeEvent>> {
        let (tx, stream) = event_stream::channel();
        let subscription = self.subscribe_listener(SubscribeListener::events(tx))?;
        Ok(stream.attach(subscription))
    }

    pub(crate) fn subscribe_listener(&self, listener: SubscribeListener) -> Result<Subscription> {
        unsafe {
            listener::subscribe_native(
                &LISTENERS,
                listener,
                subscribe_listener,
                sys::nim_subscription_service_add_subscribe_listener,
                sys::nim_subscription_service_remove_subscribe_listener,
                sys::nim_subscription_service_release_subscribe_listener,
            )
        }
    }
}

unsafe extern "C" fn receive_custom_user_status_published(
    result: *const sys::CustomUserStatusPublishResult,
    user_data: *mut c_void,
) {
    request::complete(user_data, || {
        let result = result
            .as_ref()
            .ok_or_else(|| Error::new(ErrorCode::Internal, "missing publish result"))?;
        Ok(CustomUserStatusPublishResult {
            unique_id: text(result.unique_id),
            server_id: text(result.server_id),
            publish_time: result.publish_time,
        })
    });
}

unsafe extern "C" fn receive_user_status_subscriptions(
    results: *const sys::UserStatusSubscribeResult,
    count: usize,
    user_data: *mut c_void,
) {
    request::complete(user_data, || {
        Ok(slice(results, count)
            .iter()
            .map(|r| UserStatusSubscribeResult {
                account_id: text(r.account_id),
                duration: r.duration,
                subscribe_time: r.subscribe_time,
            })
            .collect::<Vec<_>>())
    });
}

pub(crate) fn subscribe_listener(user_data: *mut c_void) -> sys::SubscribeListener {
    sys::SubscribeListener {
        has_listener: Some(has_listener),
        on_user_status_changed: Some(on_user_status_changed),
        release: Some(listener::release_registration_id),
        user_data,
    }
}

unsafe extern "C" fn has_listener(event: i32, user_data: *mut c_void) -> u8 {
    let registration_id = *user_data.cast::<u64>();
    use sys::subscription_event::*;
    listener::interested(&LISTENERS, registration_id, |l| match event {
        USER_STATUS_CHANGED => l.on_user_status_changed.is_some(),
        _ => false,
    }) as u8
}

unsafe extern "C" fn on_user_status_changed(
    statuses: *const sys::UserStatus,
    count: usize,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let events: Vec<_> = slice(statuses, count)
        .iter()
        .map(|s| UserStatus {
            account_id: text(s.account_id),
            status_type: s.status_type,
            client_type: s.client_type.into(),
            publish_time: s.publish_time,
            unique_id: optional_text(s.unique_id),
            duration: s.duration.as_ref().copied(),
            extension: optional_text(s.extension),
            server_extension: optional_text(s.server_extension),
        })
        .collect();
    listener::dispatch(&LISTENERS, registration_id, |listener| {
        if let Some(f) = &listener.on_user_status_changed {
            f(&events);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_batches_preserve_custom_values_optional_fields_and_registration_id() {
        let (tx, rx) = std::sync::mpsc::channel();
        let registration_id = listener::next_id();
        let subscription = listener::subscribe(
            &LISTENERS,
            registration_id,
            SubscribeListener {
                on_user_status_changed: Some(Box::new(move |batch| {
                    tx.send(batch.to_vec()).unwrap()
                })),
            },
        );
        let wants = |registration_id: u64, event| unsafe {
            has_listener(
                event,
                std::ptr::from_ref(&registration_id).cast_mut().cast(),
            )
        };
        let event = sys::subscription_event::USER_STATUS_CHANGED;
        assert_eq!(wants(registration_id, event), 1);
        assert_eq!(wants(listener::next_id(), event), 0);
        let duration = 60;
        let mut status = sys::UserStatus {
            account_id: "alice".into(),
            status_type: u32::MAX,
            client_type: 64,
            publish_time: 1_700_000_000_001,
            unique_id: "status-id".into(),
            duration: &duration,
            extension: "".into(),
            server_extension: Default::default(),
        };
        unsafe {
            on_user_status_changed(
                &status,
                1,
                std::ptr::from_ref(&(registration_id + 1)).cast_mut().cast(),
            );
            on_user_status_changed(
                &status,
                1,
                std::ptr::from_ref(&registration_id).cast_mut().cast(),
            );
            status.duration = std::ptr::null();
            on_user_status_changed(
                &status,
                1,
                std::ptr::from_ref(&registration_id).cast_mut().cast(),
            );
        }
        subscription.unsubscribe();
        assert_eq!(wants(registration_id, event), 0);
        unsafe {
            on_user_status_changed(
                &status,
                1,
                std::ptr::from_ref(&registration_id).cast_mut().cast(),
            )
        };
        let event = &rx.try_recv().unwrap()[0];
        assert_eq!(event.account_id, "alice");
        assert_eq!(event.status_type, u32::MAX);
        assert_eq!(event.client_type, LoginClientType::MacOs);
        assert_eq!(event.publish_time, 1_700_000_000_001);
        assert_eq!(event.unique_id.as_deref(), Some("status-id"));
        assert_eq!(event.duration, Some(60));
        assert_eq!(event.extension.as_deref(), Some(""));
        assert!(event.server_extension.is_none());
        assert_eq!(rx.try_recv().unwrap()[0].duration, None);
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn account_views_preserve_order_and_empty_list() {
        let accounts = ["alpha".to_owned(), "beta".to_owned()];
        let views = account_views(&accounts);
        assert_eq!(unsafe { text(views[0]) }, "alpha");
        assert_eq!(unsafe { text(views[1]) }, "beta");
        assert!(account_views(&[]).is_empty());
    }
}
