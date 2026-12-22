use crate::*;
use listener::{dispatch, Subscribers};
pub(crate) static LISTENERS: Subscribers<FriendListener> = Subscribers::new();

pub(crate) fn friend_listener(user_data: *mut c_void) -> sys::FriendListener {
    sys::FriendListener {
        has_listener: Some(has_listener),
        on_friend_added: Some(on_friend_added),
        on_friend_deleted: Some(on_friend_deleted),
        on_friend_add_application: Some(on_friend_add_application),
        on_friend_add_rejected: Some(on_friend_add_rejected),
        on_friend_info_changed: Some(on_friend_info_changed),
        release: Some(listener::release_registration_id),
        user_data,
    }
}

unsafe extern "C" fn has_listener(event: i32, user_data: *mut c_void) -> u8 {
    let registration_id = *user_data.cast::<u64>();
    use sys::friend_event::*;
    listener::interested(&LISTENERS, registration_id, |l| match event {
        FRIEND_ADDED => l.on_friend_added.is_some(),
        FRIEND_DELETED => l.on_friend_deleted.is_some(),
        FRIEND_ADD_APPLICATION => l.on_friend_add_application.is_some(),
        FRIEND_ADD_REJECTED => l.on_friend_add_rejected.is_some(),
        FRIEND_INFO_CHANGED => l.on_friend_info_changed.is_some(),
        _ => false,
    }) as u8
}

unsafe extern "C" fn on_friend_added(friend_info: sys::Friend, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    let friend_info: Friend = Friend::from_raw(&friend_info);
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_friend_added {
            f(&friend_info);
        }
    });
}
unsafe extern "C" fn on_friend_deleted(
    account_id: sys::StringView,
    deletion_type: i32,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let account_id: String = text(account_id);
    let deletion_type: FriendDeletionType = FriendDeletionType::from(deletion_type);
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_friend_deleted {
            f(&account_id, deletion_type);
        }
    });
}
unsafe extern "C" fn on_friend_add_application(
    application_info: sys::FriendAddApplication,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let application_info: FriendAddApplication = FriendAddApplication::from_raw(&application_info);
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_friend_add_application {
            f(&application_info);
        }
    });
}
unsafe extern "C" fn on_friend_add_rejected(
    rejection_info: sys::FriendAddApplication,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let rejection_info: FriendAddApplication = FriendAddApplication::from_raw(&rejection_info);
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_friend_add_rejected {
            f(&rejection_info);
        }
    });
}
unsafe extern "C" fn on_friend_info_changed(friend_info: sys::Friend, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    let friend_info: Friend = Friend::from_raw(&friend_info);
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_friend_info_changed {
            f(&friend_info);
        }
    });
}
unsafe extern "C" fn receive_friend_list(value: *const sys::FriendList, user_data: *mut c_void) {
    request::result(user_data, value.as_ref(), |value| -> Vec<Friend> {
        slice(value.data, value.len)
            .iter()
            .map(|v| Friend::from_raw(v))
            .collect()
    });
}
unsafe extern "C" fn receive_friend_add_application_result(
    value: *const sys::FriendAddApplicationResult,
    user_data: *mut c_void,
) {
    request::result(
        user_data,
        value.as_ref(),
        |value| -> FriendAddApplicationResult { FriendAddApplicationResult::from_raw(value) },
    );
}
impl FriendService {
    /// 订阅 [`FriendEvent`]。每次调用返回独立的有界事件流，丢弃流即退订。
    /// 客户端未初始化、实例失效或原生注册失败时返回错误。慢消费者处理见 [`EventStream`]。
    ///
    /// ```no_run
    /// use futures_util::StreamExt;
    /// use nim::{FriendService, FriendEvent, Result};
    ///
    /// async fn watch(service: &FriendService, mut handle: impl FnMut(FriendEvent)) -> Result<()> {
    ///     let mut events = service.subscribe()?;
    ///     while let Some(event) = events.next().await {
    ///         handle(event?);
    ///     }
    ///     Ok(())
    /// }
    /// ```
    pub fn subscribe(&self) -> Result<EventStream<FriendEvent>> {
        let (tx, stream) = event_stream::channel();
        let subscription = self.subscribe_listener(FriendListener::events(tx))?;
        Ok(stream.attach(subscription))
    }

    pub(crate) fn subscribe_listener(&self, listener: FriendListener) -> Result<Subscription> {
        unsafe {
            listener::subscribe_native(
                &LISTENERS,
                listener,
                friend_listener,
                sys::nim_friend_service_add_friend_listener,
                sys::nim_friend_service_remove_friend_listener,
                sys::nim_friend_service_release_friend_listener,
            )
        }
    }
    /// 添加好友
    /// - `account_id` 账号 ID
    /// - `params` 添加好友参数
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn add_friend(service: &FriendService, account_id: &str, params: &FriendAddParams) -> Result<()> {
    ///     service.add_friend(account_id, params).await
    /// }
    /// ```
    pub async fn add_friend(&self, account_id: &str, params: &FriendAddParams) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_friend_service_add_friend(
                account_id.into(),
                &params.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 删除好友
    /// - `account_id` 账号 ID
    /// - `params` 删除好友参数
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn delete_friend(service: &FriendService, account_id: &str, params: &FriendDeleteParams) -> Result<()> {
    ///     service.delete_friend(account_id, params).await
    /// }
    /// ```
    pub async fn delete_friend(&self, account_id: &str, params: &FriendDeleteParams) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_friend_service_delete_friend(
                account_id.into(),
                &params.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 接受好友申请，调用该 API 后该申请的状态会变为已同意，同时标记为已读
    /// - `application` 好友申请
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn accept_add_application(service: &FriendService, application: &FriendAddApplication) -> Result<()> {
    ///     service.accept_add_application(application).await
    /// }
    /// ```
    pub async fn accept_add_application(&self, application: &FriendAddApplication) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_friend_service_accept_add_application(
                &application.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 拒绝好友申请，在调用此 API 后该申请的状态会变为已拒绝，同时标记为已读
    /// - `application` 好友申请
    /// - `postscript` 附言
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn reject_add_application(service: &FriendService, application: &FriendAddApplication, postscript: &str) -> Result<()> {
    ///     service.reject_add_application(application, postscript).await
    /// }
    /// ```
    pub async fn reject_add_application(
        &self,
        application: &FriendAddApplication,
        postscript: &str,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_friend_service_reject_add_application(
                &application.to_raw(inputs),
                postscript.into(),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 设置好友信息
    /// - `account_id` 账号 ID
    /// - `params` 设置好友信息参数
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn set_friend_info(service: &FriendService, account_id: &str, params: &FriendSetParams) -> Result<()> {
    ///     service.set_friend_info(account_id, params).await
    /// }
    /// ```
    pub async fn set_friend_info(&self, account_id: &str, params: &FriendSetParams) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_friend_service_set_friend_info(
                account_id.into(),
                &params.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 获取好友列表
    ///
    /// 成功时返回 `Vec<Friend>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_friend_list(service: &FriendService) -> Result<Vec<Friend>> {
    ///     service.get_friend_list().await
    /// }
    /// ```
    pub async fn get_friend_list(&self) -> Result<Vec<Friend>> {
        request::send(|failure, user_data| unsafe {
            sys::nim_friend_service_get_friend_list(Some(receive_friend_list), failure, user_data)
        })
        .await
    }
    /// 根据账号 ID 获取好友信息
    /// - `account_ids` 账号 ID 列表
    ///
    /// 成功时返回 `Vec<Friend>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_friend_by_ids(service: &FriendService, account_ids: &[String]) -> Result<Vec<Friend>> {
    ///     service.get_friend_by_ids(account_ids).await
    /// }
    /// ```
    pub async fn get_friend_by_ids(&self, account_ids: &[String]) -> Result<Vec<Friend>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_friend_service_get_friend_by_ids(
                sys::StringList {
                    data: inputs.list(
                        account_ids
                            .iter()
                            .map(|item| item.as_str().into())
                            .collect(),
                    ),
                    len: account_ids.len(),
                },
                Some(receive_friend_list),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 根据账号 ID 检查好友状态
    /// - `account_ids` 账号 ID 列表
    ///
    /// 成功时返回 `BTreeMap<String, bool>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn check_friend(service: &FriendService, account_ids: &[String]) -> Result<std::collections::BTreeMap<String, bool>> {
    ///     service.check_friend(account_ids).await
    /// }
    /// ```
    pub async fn check_friend(&self, account_ids: &[String]) -> Result<BTreeMap<String, bool>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_friend_service_check_friend(
                sys::StringList {
                    data: inputs.list(
                        account_ids
                            .iter()
                            .map(|item| item.as_str().into())
                            .collect(),
                    ),
                    len: account_ids.len(),
                },
                Some(request::string_bool_map),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 获取申请添加好友信息列表
    /// - `option` 查询申请添加好友相关信息参数
    ///
    /// 成功时返回 `FriendAddApplicationResult`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_add_application_list(service: &FriendService, option: &FriendAddApplicationQueryOption) -> Result<FriendAddApplicationResult> {
    ///     service.get_add_application_list(option).await
    /// }
    /// ```
    pub async fn get_add_application_list(
        &self,
        option: &FriendAddApplicationQueryOption,
    ) -> Result<FriendAddApplicationResult> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_friend_service_get_add_application_list(
                &option.to_raw(inputs),
                Some(receive_friend_add_application_result),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 获取申请添加好友未读数 统计所有状态为未处理，且未读的数量
    ///
    /// 成功时返回 `u32`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_add_application_unread_count(service: &FriendService) -> Result<u32> {
    ///     service.get_add_application_unread_count().await
    /// }
    /// ```
    pub async fn get_add_application_unread_count(&self) -> Result<u32> {
        request::send(|failure, user_data| unsafe {
            sys::nim_friend_service_get_add_application_unread_count(
                Some(request::count),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 设置好友申请已读 调用该方法，历史数据未读数据均标记为已读
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn set_add_application_read(service: &FriendService) -> Result<()> {
    ///     service.set_add_application_read().await
    /// }
    /// ```
    pub async fn set_add_application_read(&self) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            sys::nim_friend_service_set_add_application_read(
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 设置好友申请已读 调用该方法，仅同一组（申请者相同的）未读申请信息标记为已读
    /// - `application` 申请添加好友的相关信息
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn set_add_application_read_ex(service: &FriendService, application: Option<&FriendAddApplication>) -> Result<()> {
    ///     service.set_add_application_read_ex(application).await
    /// }
    /// ```
    pub async fn set_add_application_read_ex(
        &self,
        application: Option<&FriendAddApplication>,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_friend_service_set_add_application_read_ex(
                application.map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 根据关键字搜索好友信息
    /// - `option` 好友搜索相关参数
    ///
    /// 成功时返回匹配的好友列表。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn search_friend_by_option(service: &FriendService, option: &FriendSearchOption) -> Result<Vec<Friend>> {
    ///     service.search_friend_by_option(option).await
    /// }
    /// ```
    pub async fn search_friend_by_option(
        &self,
        option: &FriendSearchOption,
    ) -> Result<Vec<Friend>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_friend_service_search_friend_by_option(
                &option.to_raw(inputs),
                Some(receive_friend_list),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 清空所有好友申请
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn clear_all_add_application(service: &FriendService) -> Result<()> {
    ///     service.clear_all_add_application().await
    /// }
    /// ```
    pub async fn clear_all_add_application(&self) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            sys::nim_friend_service_clear_all_add_application(
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 清空所有添加好友申请（高级接口，可指定清理类型）。SDK 10.9.60 起支持。
    /// - `option` 清除好友申请选项
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn clear_all_add_application_ex(service: &FriendService, option: &FriendClearAddApplicationOption) -> Result<()> {
    ///     service.clear_all_add_application_ex(option).await
    /// }
    /// ```
    pub async fn clear_all_add_application_ex(
        &self,
        option: &FriendClearAddApplicationOption,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_friend_service_clear_all_add_application_ex(
                &option.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 删除好友申请
    /// - `application` 好友申请
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn delete_add_application(service: &FriendService, application: &FriendAddApplication) -> Result<()> {
    ///     service.delete_add_application(application).await
    /// }
    /// ```
    pub async fn delete_add_application(&self, application: &FriendAddApplication) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_friend_service_delete_add_application(
                &application.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
}
