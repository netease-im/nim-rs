use crate::*;
use listener::{dispatch, Subscribers};
pub(crate) static LISTENERS: Subscribers<SignallingListener> = Subscribers::new();

pub(crate) fn signalling_listener(user_data: *mut c_void) -> sys::SignallingListener {
    sys::SignallingListener {
        has_listener: Some(has_listener),
        on_online_event: Some(on_online_event),
        on_offline_event: Some(on_offline_event),
        on_multi_client_event: Some(on_multi_client_event),
        on_sync_room_info_list: Some(on_sync_room_info_list),
        release: Some(listener::release_registration_id),
        user_data,
    }
}

unsafe extern "C" fn has_listener(event: i32, user_data: *mut c_void) -> u8 {
    let registration_id = *user_data.cast::<u64>();
    use sys::signalling_service_event::*;
    listener::interested(&LISTENERS, registration_id, |l| match event {
        ONLINE_EVENT => l.on_online_event.is_some(),
        OFFLINE_EVENT => l.on_offline_event.is_some(),
        MULTI_CLIENT_EVENT => l.on_multi_client_event.is_some(),
        SYNC_ROOM_INFO_LIST => l.on_sync_room_info_list.is_some(),
        _ => false,
    }) as u8
}

unsafe extern "C" fn on_online_event(event: sys::SignallingEvent, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    let event: SignallingEvent = SignallingEvent::from_raw(&event);
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_online_event {
            f(&event);
        }
    });
}
unsafe extern "C" fn on_offline_event(events: sys::SignallingEventList, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    let events: Vec<SignallingEvent> = slice(events.data, events.len)
        .iter()
        .map(|v| SignallingEvent::from_raw(v))
        .collect();
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_offline_event {
            f(&events);
        }
    });
}
unsafe extern "C" fn on_multi_client_event(event: sys::SignallingEvent, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    let event: SignallingEvent = SignallingEvent::from_raw(&event);
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_multi_client_event {
            f(&event);
        }
    });
}
unsafe extern "C" fn on_sync_room_info_list(
    room_info_list: sys::SignallingRoomInfoList,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let room_info_list: Vec<SignallingRoomInfo> = slice(room_info_list.data, room_info_list.len)
        .iter()
        .map(|v| SignallingRoomInfo::from_raw(v))
        .collect();
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_sync_room_info_list {
            f(&room_info_list);
        }
    });
}
unsafe extern "C" fn receive_signalling_call_result(
    value: *const sys::SignallingCallResult,
    user_data: *mut c_void,
) {
    request::result(user_data, value.as_ref(), |value| -> SignallingCallResult {
        SignallingCallResult::from_raw(value)
    });
}
unsafe extern "C" fn receive_signalling_call_setup_result(
    value: *const sys::SignallingCallSetupResult,
    user_data: *mut c_void,
) {
    request::result(
        user_data,
        value.as_ref(),
        |value| -> SignallingCallSetupResult { SignallingCallSetupResult::from_raw(value) },
    );
}
unsafe extern "C" fn receive_signalling_channel_info(
    value: *const sys::SignallingChannelInfo,
    user_data: *mut c_void,
) {
    request::result(
        user_data,
        value.as_ref(),
        |value| -> SignallingChannelInfo { SignallingChannelInfo::from_raw(value) },
    );
}
unsafe extern "C" fn receive_signalling_join_result(
    value: *const sys::SignallingJoinResult,
    user_data: *mut c_void,
) {
    request::result(user_data, value.as_ref(), |value| -> SignallingJoinResult {
        SignallingJoinResult::from_raw(value)
    });
}
unsafe extern "C" fn receive_signalling_room_info(
    value: *const sys::SignallingRoomInfo,
    user_data: *mut c_void,
) {
    request::result(user_data, value.as_ref(), |value| -> SignallingRoomInfo {
        SignallingRoomInfo::from_raw(value)
    });
}
impl SignallingService {
    /// 订阅 [`SignallingServiceEvent`]。每次调用返回独立的有界事件流，丢弃流即退订。
    /// 客户端未初始化、实例失效或原生注册失败时返回错误。慢消费者处理见 [`EventStream`]。
    ///
    /// ```no_run
    /// use futures_util::StreamExt;
    /// use nim::{SignallingService, SignallingServiceEvent, Result};
    ///
    /// async fn watch(service: &SignallingService, mut handle: impl FnMut(SignallingServiceEvent)) -> Result<()> {
    ///     let mut events = service.subscribe()?;
    ///     while let Some(event) = events.next().await {
    ///         handle(event?);
    ///     }
    ///     Ok(())
    /// }
    /// ```
    pub fn subscribe(&self) -> Result<EventStream<SignallingServiceEvent>> {
        let (tx, stream) = event_stream::channel();
        let subscription = self.subscribe_listener(SignallingListener::events(tx))?;
        Ok(stream.attach(subscription))
    }

    pub(crate) fn subscribe_listener(&self, listener: SignallingListener) -> Result<Subscription> {
        unsafe {
            listener::subscribe_native(
                &LISTENERS,
                listener,
                signalling_listener,
                sys::nim_signalling_service_add_signalling_listener,
                sys::nim_signalling_service_remove_signalling_listener,
                sys::nim_signalling_service_release_signalling_listener,
            )
        }
    }
    /// 直接呼叫对方加入房间 信令正常流程为 - 创建房间（createRoom），房间创建默认有效时间 2 个小时， - 自己加入房间（join） - 邀请对方加入房间（invite） 上述的房间是信令的房间，不是音视频的房间，因此需要三次向服务器交互才能建立相关流程 call 接口同时由服务器实现了上述三个接口的功能，可以加速呼叫流程，如果你需要精确控制每一步，则需要调用上述每一个接口
    /// - `params` 呼叫参数
    ///
    /// 成功时返回 `SignallingCallResult`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn call(service: &SignallingService, params: &SignallingCallParams) -> Result<SignallingCallResult> {
    ///     service.call(params).await
    /// }
    /// ```
    pub async fn call(&self, params: &SignallingCallParams) -> Result<SignallingCallResult> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_signalling_service_call(
                &params.to_raw(inputs),
                Some(receive_signalling_call_result),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 呼叫建立，包括加入信令频道房间，同时接受对方呼叫 - 组合接口（join+accept） - 如果需要详细处理每一步骤，则可以单独调用 join 接口，之后再调用 accept 接口
    /// - `params` 建立呼叫参数
    ///
    /// 成功时返回 `SignallingCallSetupResult`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn call_setup(service: &SignallingService, params: &SignallingCallSetupParams) -> Result<SignallingCallSetupResult> {
    ///     service.call_setup(params).await
    /// }
    /// ```
    pub async fn call_setup(
        &self,
        params: &SignallingCallSetupParams,
    ) -> Result<SignallingCallSetupResult> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_signalling_service_call_setup(
                &params.to_raw(inputs),
                Some(receive_signalling_call_setup_result),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 创建信令房间 频道与房间一一对应，可以理解为同一概念，相同的频道名，在服务器同时只能存在一个 房间创建默认有效时间 2 个小时，房间人数默认上限 100 人
    /// - `channel_type` 频道类型
    /// - `channel_name` 频道名称， 建议使用与业务有相关场景的名称，便于页面显示
    /// - `channel_extension` 频道相关扩展字段，长度限制 4096，与频道绑定，JSON 格式
    ///
    /// 成功时返回 `SignallingChannelInfo`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn create_room(service: &SignallingService, channel_type: SignallingChannelType, channel_name: Option<&str>, channel_extension: Option<&str>) -> Result<SignallingChannelInfo> {
    ///     service.create_room(channel_type, channel_name, channel_extension).await
    /// }
    /// ```
    pub async fn create_room(
        &self,
        channel_type: SignallingChannelType,
        channel_name: Option<&str>,
        channel_extension: Option<&str>,
    ) -> Result<SignallingChannelInfo> {
        request::send(|failure, user_data| unsafe {
            sys::nim_signalling_service_create_room(
                i32::from(channel_type),
                optional_view(channel_name),
                optional_view(channel_extension),
                Some(receive_signalling_channel_info),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 关闭信令房间接口 该接口调用后会触发关闭通知给房间内所有人，房间内的所有人均可以调用该接口 信令房间如果没有主动调用接口关闭，会等待 2 个小时，2 个小时没有新的用户加入，则服务器自行销毁对应的信令房间
    /// - `channel_id` 频道 ID
    /// - `offline_enabled` 是否支持离线推送，如果支持离线推送，用户离线后，仍然可以收到信令通知
    /// - `server_extension` 服务器扩展字段，长度限制 4096，JSON 格式
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn close_room(service: &SignallingService, channel_id: &str, offline_enabled: bool, server_extension: Option<&str>) -> Result<()> {
    ///     service.close_room(channel_id, offline_enabled, server_extension).await
    /// }
    /// ```
    pub async fn close_room(
        &self,
        channel_id: &str,
        offline_enabled: bool,
        server_extension: Option<&str>,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            sys::nim_signalling_service_close_room(
                channel_id.into(),
                u8::from(offline_enabled),
                optional_view(server_extension),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 加入信令房间接口 该接口调用后会触发加入通知给房间内所有人，默认有效期为 5 分钟
    /// - `params` 加入房间参数
    ///
    /// 成功时返回 `SignallingJoinResult`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn join_room(service: &SignallingService, params: &SignallingJoinParams) -> Result<SignallingJoinResult> {
    ///     service.join_room(params).await
    /// }
    /// ```
    pub async fn join_room(&self, params: &SignallingJoinParams) -> Result<SignallingJoinResult> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_signalling_service_join_room(
                &params.to_raw(inputs),
                Some(receive_signalling_join_result),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 离开信令房间接口 该接口调用后会触发离开通知给房间内所有人
    /// - `channel_id` 频道 ID
    /// - `offline_enabled` 是否支持离线推送，如果支持离线推送，用户离线后，仍然可以收到信令通知
    /// - `server_extension` 服务器扩展字段，长度限制 4096，JSON 格式
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn leave_room(service: &SignallingService, channel_id: &str, offline_enabled: bool, server_extension: Option<&str>) -> Result<()> {
    ///     service.leave_room(channel_id, offline_enabled, server_extension).await
    /// }
    /// ```
    pub async fn leave_room(
        &self,
        channel_id: &str,
        offline_enabled: bool,
        server_extension: Option<&str>,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            sys::nim_signalling_service_leave_room(
                channel_id.into(),
                u8::from(offline_enabled),
                optional_view(server_extension),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 邀请成员加入信令房间接口，房间内的人均可以发送邀请 该接口调用后会触发邀请通知给对方， 发送方可以配置是否需要发送推送，默认情况下不推送
    /// - `params` 邀请参数
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn invite(service: &SignallingService, params: &SignallingInviteParams) -> Result<()> {
    ///     service.invite(params).await
    /// }
    /// ```
    pub async fn invite(&self, params: &SignallingInviteParams) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_signalling_service_invite(
                &params.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 取消之前的邀请成员加入信令房间接口 - 该接口调用后会触发取消邀请通知给对方 - 只能取消自己的邀请请求
    /// - `params` 取消邀请参数
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn cancel_invite(service: &SignallingService, params: &SignallingCancelInviteParams) -> Result<()> {
    ///     service.cancel_invite(params).await
    /// }
    /// ```
    pub async fn cancel_invite(&self, params: &SignallingCancelInviteParams) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_signalling_service_cancel_invite(
                &params.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 拒绝别人的邀请加入信令房间请求，该接口调用后会触发拒绝邀请通知给对方
    /// - `params` 拒绝邀请参数
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn reject_invite(service: &SignallingService, params: &SignallingRejectInviteParams) -> Result<()> {
    ///     service.reject_invite(params).await
    /// }
    /// ```
    pub async fn reject_invite(&self, params: &SignallingRejectInviteParams) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_signalling_service_reject_invite(
                &params.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 接受别人的邀请加入信令房间请求，该接口调用后会触发接受邀请通知给对方
    /// - `params` 接受邀请参数
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn accept_invite(service: &SignallingService, params: &SignallingAcceptInviteParams) -> Result<()> {
    ///     service.accept_invite(params).await
    /// }
    /// ```
    pub async fn accept_invite(&self, params: &SignallingAcceptInviteParams) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_signalling_service_accept_invite(
                &params.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 发送自定义控制指令，可以实现自定义相关的业务逻辑 可以发送给指定用户，如果不指定，则发送给信令房间内的所有人 该接口不做成员校验，允许非频道房间内的成员调用，但是接受者必须在频道房间内或者是创建者 接口调用后会发送一个控制通知 - 如果指定了接受者： 则通知发送给接受者 - 如果未指定接受者：则发送给房间内的所有人 - 通知仅发在线
    /// - `channel_id` 频道 ID
    /// - `receiver_account_id` 接受者账号 ID，如果不指定，则发送给房间内的所有人
    /// - `server_extension` 服务器扩展字段，长度限制 4096，JSON 格式
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn send_control(service: &SignallingService, channel_id: &str, receiver_account_id: Option<&str>, server_extension: Option<&str>) -> Result<()> {
    ///     service.send_control(channel_id, receiver_account_id, server_extension).await
    /// }
    /// ```
    pub async fn send_control(
        &self,
        channel_id: &str,
        receiver_account_id: Option<&str>,
        server_extension: Option<&str>,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            sys::nim_signalling_service_send_control(
                channel_id.into(),
                optional_view(receiver_account_id),
                optional_view(server_extension),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 根据频道名称查询频道房间信息
    /// - `channel_name` 频道名称
    ///
    /// 成功时返回 `SignallingRoomInfo`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_room_info_by_channel_name(service: &SignallingService, channel_name: &str) -> Result<SignallingRoomInfo> {
    ///     service.get_room_info_by_channel_name(channel_name).await
    /// }
    /// ```
    pub async fn get_room_info_by_channel_name(
        &self,
        channel_name: &str,
    ) -> Result<SignallingRoomInfo> {
        request::send(|failure, user_data| unsafe {
            sys::nim_signalling_service_get_room_info_by_channel_name(
                channel_name.into(),
                Some(receive_signalling_room_info),
                failure,
                user_data,
            )
        })
        .await
    }
}
