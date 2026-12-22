use crate::*;
use listener::{dispatch, Subscribers};
pub(crate) static LISTENERS: Subscribers<UserListener> = Subscribers::new();

pub(crate) fn user_listener(user_data: *mut c_void) -> sys::UserListener {
    sys::UserListener {
        has_listener: Some(has_listener),
        on_user_profile_changed: Some(on_user_profile_changed),
        on_block_list_added: Some(on_block_list_added),
        on_block_list_removed: Some(on_block_list_removed),
        release: Some(listener::release_registration_id),
        user_data,
    }
}

unsafe extern "C" fn has_listener(event: i32, user_data: *mut c_void) -> u8 {
    let registration_id = *user_data.cast::<u64>();
    use sys::user_event::*;
    listener::interested(&LISTENERS, registration_id, |l| match event {
        USER_PROFILE_CHANGED => l.on_user_profile_changed.is_some(),
        BLOCK_LIST_ADDED => l.on_block_list_added.is_some(),
        BLOCK_LIST_REMOVED => l.on_block_list_removed.is_some(),
        _ => false,
    }) as u8
}

unsafe extern "C" fn on_user_profile_changed(users: sys::UserList, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    let users: Vec<User> = slice(users.data, users.len)
        .iter()
        .map(|v| User::from_raw(v))
        .collect();
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_user_profile_changed {
            f(&users);
        }
    });
}
unsafe extern "C" fn on_block_list_added(user: sys::User, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    let user: User = User::from_raw(&user);
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_block_list_added {
            f(&user);
        }
    });
}
unsafe extern "C" fn on_block_list_removed(account_id: sys::StringView, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    let account_id: String = text(account_id);
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_block_list_removed {
            f(&account_id);
        }
    });
}
unsafe extern "C" fn receive_user_list(value: *const sys::UserList, user_data: *mut c_void) {
    request::result(user_data, value.as_ref(), |value| -> Vec<User> {
        slice(value.data, value.len)
            .iter()
            .map(|v| User::from_raw(v))
            .collect()
    });
}
impl UserService {
    /// 订阅 [`UserEvent`]。每次调用返回独立的有界事件流，丢弃流即退订。
    /// 客户端未初始化、实例失效或原生注册失败时返回错误。慢消费者处理见 [`EventStream`]。
    ///
    /// ```no_run
    /// use futures_util::StreamExt;
    /// use nim::{UserService, UserEvent, Result};
    ///
    /// async fn watch(service: &UserService, mut handle: impl FnMut(UserEvent)) -> Result<()> {
    ///     let mut events = service.subscribe()?;
    ///     while let Some(event) = events.next().await {
    ///         handle(event?);
    ///     }
    ///     Ok(())
    /// }
    /// ```
    pub fn subscribe(&self) -> Result<EventStream<UserEvent>> {
        let (tx, stream) = event_stream::channel();
        let subscription = self.subscribe_listener(UserListener::events(tx))?;
        Ok(stream.attach(subscription))
    }

    pub(crate) fn subscribe_listener(&self, listener: UserListener) -> Result<Subscription> {
        unsafe {
            listener::subscribe_native(
                &LISTENERS,
                listener,
                user_listener,
                sys::nim_user_service_add_user_listener,
                sys::nim_user_service_remove_user_listener,
                sys::nim_user_service_release_user_listener,
            )
        }
    }
    /// 根据用户账号列表获取用户资料
    /// - `account_ids` 用户账号列表
    ///
    /// 成功时返回 `Vec<User>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_user_list(service: &UserService, account_ids: &[String]) -> Result<Vec<User>> {
    ///     service.get_user_list(account_ids).await
    /// }
    /// ```
    pub async fn get_user_list(&self, account_ids: &[String]) -> Result<Vec<User>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_user_service_get_user_list(
                sys::StringList {
                    data: inputs.list(
                        account_ids
                            .iter()
                            .map(|item| item.as_str().into())
                            .collect(),
                    ),
                    len: account_ids.len(),
                },
                Some(receive_user_list),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 更新自己的用户资料
    /// - `update_params` 更新参数
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn update_self_user_profile(service: &UserService, update_params: &UserUpdateParams) -> Result<()> {
    ///     service.update_self_user_profile(update_params).await
    /// }
    /// ```
    pub async fn update_self_user_profile(&self, update_params: &UserUpdateParams) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_user_service_update_self_user_profile(
                &update_params.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 添加用户到黑名单中
    /// - `account_id` 用户账号
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn add_user_to_block_list(service: &UserService, account_id: &str) -> Result<()> {
    ///     service.add_user_to_block_list(account_id).await
    /// }
    /// ```
    pub async fn add_user_to_block_list(&self, account_id: &str) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            sys::nim_user_service_add_user_to_block_list(
                account_id.into(),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 从黑名单中移除用户
    /// - `account_id` 用户账号
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn remove_user_from_block_list(service: &UserService, account_id: &str) -> Result<()> {
    ///     service.remove_user_from_block_list(account_id).await
    /// }
    /// ```
    pub async fn remove_user_from_block_list(&self, account_id: &str) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            sys::nim_user_service_remove_user_from_block_list(
                account_id.into(),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 获取黑名单列表
    ///
    /// 成功时返回 `Vec<String>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_block_list(service: &UserService) -> Result<Vec<String>> {
    ///     service.get_block_list().await
    /// }
    /// ```
    pub async fn get_block_list(&self) -> Result<Vec<String>> {
        request::send(|failure, user_data| unsafe {
            sys::nim_user_service_get_block_list(Some(request::strings), failure, user_data)
        })
        .await
    }
    /// 根据用户账号列表从服务器获取用户资料
    /// - `account_ids` 需要获取用户资料的账号列表
    ///
    /// 成功时返回 `Vec<User>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_user_list_from_cloud(service: &UserService, account_ids: &[String]) -> Result<Vec<User>> {
    ///     service.get_user_list_from_cloud(account_ids).await
    /// }
    /// ```
    pub async fn get_user_list_from_cloud(&self, account_ids: &[String]) -> Result<Vec<User>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_user_service_get_user_list_from_cloud(
                sys::StringList {
                    data: inputs.list(
                        account_ids
                            .iter()
                            .map(|item| item.as_str().into())
                            .collect(),
                    ),
                    len: account_ids.len(),
                },
                Some(receive_user_list),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 根据关键字搜索用户信息
    /// - `option` 搜索选项
    ///
    /// 成功时返回 `Vec<User>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn search_user_by_option(service: &UserService, option: &UserSearchOption) -> Result<Vec<User>> {
    ///     service.search_user_by_option(option).await
    /// }
    /// ```
    pub async fn search_user_by_option(&self, option: &UserSearchOption) -> Result<Vec<User>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_user_service_search_user_by_option(
                &option.to_raw(inputs),
                Some(receive_user_list),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 查看指定的用户列表是否在黑名单。SDK 10.9.0 起支持。
    /// - `account_ids` 用户账号列表
    ///
    /// 成功时返回 `BTreeMap<String, bool>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn check_block(service: &UserService, account_ids: &[String]) -> Result<std::collections::BTreeMap<String, bool>> {
    ///     service.check_block(account_ids).await
    /// }
    /// ```
    pub async fn check_block(&self, account_ids: &[String]) -> Result<BTreeMap<String, bool>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_user_service_check_block(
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
}
