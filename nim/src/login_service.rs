use crate::*;
use std::ptr::null_mut;
use std::sync::atomic::AtomicBool;

pub(crate) unsafe fn client_from(c: &sys::LoginClient) -> LoginClient {
    LoginClient {
        r#type: c.r#type.into(),
        os: text(c.os),
        timestamp: c.timestamp,
        custom_tag: text(c.custom_tag),
        custom_client_type: c.custom_client_type,
        client_id: text(c.client_id),
        client_ip: text(c.client_ip),
    }
}
pub(crate) unsafe fn kicked_from(k: &sys::KickedOfflineDetail) -> KickedOfflineDetail {
    KickedOfflineDetail {
        reason: k.reason.into(),
        reason_desc: text(k.reason_desc),
        client_type: k.client_type.into(),
        custom_client_type: k.custom_client_type,
    }
}

// During address lookup a second login can replace the SDK's first completion.
static LOGGING_IN: AtomicBool = AtomicBool::new(false);

struct LoginGuard;
impl LoginGuard {
    fn begin() -> Result<Self> {
        if LOGGING_IN.swap(true, Ordering::Relaxed) {
            return Err(Error::new(
                ErrorCode::IllegalState,
                "login already in progress",
            ));
        }
        Ok(Self)
    }
}
impl Drop for LoginGuard {
    fn drop(&mut self) {
        LOGGING_IN.store(false, Ordering::Relaxed);
    }
}

impl LoginService {
    /// 使用账号 `account_id`、令牌 `token` 和登录选项 `option` 登录 IM。
    /// 默认认证需传入非空令牌。动态令牌或第三方认证可在 `option` 中设置提供器。
    /// 返回 `Ok(())` 表示登录成功，后续同步进度可通过 [`Self::get_data_sync`] 查询。
    ///
    /// 账号为空、默认认证令牌为空或字符串含 NUL 时返回参数错误（191004）。
    /// 已有登录请求等待结果或在 SDK 回调内执行时返回状态错误（190002）。
    /// 认证、网络或超时失败时，检查返回的 [`Error`]。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::{LoginOption, LoginService};
    ///
    /// async fn sign_in(service: &LoginService, account: &str, token: &str) -> nim::Result<()> {
    ///     let options = LoginOption { retry_count: 1, ..Default::default() };
    ///     service.login(account, token, options).await
    /// }
    /// ```
    pub async fn login(&self, account_id: &str, token: &str, option: LoginOption) -> Result<()> {
        let _guard = LoginGuard::begin()?;
        request::send(|failure, user_data| unsafe {
            let providers = login_providers(option.token_provider, option.login_extension_provider);
            let raw = sys::LoginOption {
                retry_count: option.retry_count,
                timeout: option.timeout,
                force_mode: option.force_mode as u8,
                auth_type: option.auth_type as i32,
                providers: providers
                    .as_ref()
                    .map_or(std::ptr::null(), std::ptr::from_ref),
                sync_level: option.sync_level as i32,
                route_config: option.route_config.raw(),
                ai_bot: option.ai_bot,
            };
            sys::nim_auth_service_login(
                account_id.into(),
                token.into(),
                &raw,
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }

    /// 退出当前账号并停止自动重连。成功返回 `Ok(())`，客户端仍可再次登录。
    /// 登录状态为 `LoginStatus::LoggingIn` 或连接状态为
    /// `ConnectStatus::Connecting` 时，SDK 会取消本次登录。
    ///
    /// 已登出且连接已断开，或在 SDK 回调内执行时，返回状态错误（190002）。
    /// 首次查询服务器地址时可能仍处于已登出且未连接的状态，此时登出失败，原登录请求可能继续。
    /// 其他登出失败原因由 [`Error`] 返回。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::LoginService;
    ///
    /// async fn sign_out(service: &LoginService) -> nim::Result<()> {
    ///     service.logout().await
    /// }
    /// ```
    pub async fn logout(&self) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            sys::nim_auth_service_logout(Some(request::done), failure, user_data)
        })
        .await
    }

    /// 让当前账号的指定其他终端下线。登录后从 [`Self::get_login_clients`] 选择
    /// `client`，SDK 只使用其 `client_id`。服务端确认该终端下线后返回 `Ok(())`。
    ///
    /// 终端 ID 为空或含 NUL 时返回参数错误（191004）。未登录或在 SDK 回调内
    /// 执行时返回状态错误（190002）。服务端未确认目标终端时返回请求失败（192006）。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::LoginService;
    ///
    /// // Disconnect only the device selected by the user.
    /// async fn disconnect_device(service: &LoginService, id: &str) -> nim::Result<bool> {
    ///     let clients = service.get_login_clients()?;
    ///     let Some(client) = clients.iter().find(|c| c.client_id == id) else {
    ///         return Ok(false);
    ///     };
    ///     service.kick_offline(client).await?;
    ///     Ok(true)
    /// }
    /// ```
    pub async fn kick_offline(&self, client: &LoginClient) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            sys::nim_auth_service_kick_offline(
                client.client_id.as_str().into(),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }

    /// 登录 IM 后按聊天室 ID `room_id` 查询聊天室连接地址，返回服务端提供的地址列表。
    /// 此操作不会进入聊天室。
    ///
    /// 房间 ID 为空或含 NUL 时返回参数错误（191004）。未登录或在 SDK 回调内
    /// 执行时返回状态错误（190002）。网络和服务端错误通过 [`Error`] 返回。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::LoginService;
    ///
    /// async fn room_addresses(service: &LoginService, room_id: &str) -> nim::Result<Vec<String>> {
    ///     let addresses = service.get_chatroom_link_address(room_id).await?;
    ///     println!("Found {} available addresses", addresses.len());
    ///     Ok(addresses)
    /// }
    /// ```
    pub async fn get_chatroom_link_address(&self, room_id: &str) -> Result<Vec<String>> {
        request::send(|failure, user_data| unsafe {
            sys::nim_auth_service_get_chatroom_link_address(
                room_id.into(),
                Some(request::strings),
                failure,
                user_data,
            )
        })
        .await
    }

    /// 观察本端登录状态。首次读取返回当前状态，后续只交付最新变化。
    /// 状态通知可能合并。如需逐次处理登录事件，请使用 [`Self::subscribe`]。
    /// 客户端未初始化、正在关闭、回调中访问忙碌的客户端或注册监听失败时返回错误。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use futures_util::StreamExt;
    ///
    /// async fn observe(service: &nim::LoginService) -> nim::Result<()> {
    ///     let mut status = service.watch_status()?;
    ///     while let Some(next) = status.next().await {
    ///         println!("{:?}", next?);
    ///     }
    ///     Ok(())
    /// }
    /// ```
    pub fn watch_status(&self) -> Result<StateStream<LoginStatus>> {
        let id = listener::next_id();
        StateStream::watch(
            |notify| {
                self.subscribe_listener(LoginListener {
                    watch_id: Some(id),
                    on_login_status: Some(Box::new(move |_| {
                        // A full channel already has a wakeup. A closed one has no reader.
                        notify.try_send(()).ok();
                    })),
                    ..Default::default()
                })
            },
            move || {
                // A queued callback may outlive its registration. Validate and read
                // under one lifecycle guard so an old watch never sees a new client.
                let active = active()?;
                if !*active || !listener::LOGIN.contains(|l| l.watch_id == Some(id)) {
                    return Ok(None);
                }
                Self::read_login_status().map(Some)
            },
        )
    }

    /// 读取当前账号登录状态。需要持续跟踪时可使用 [`Self::watch_status`]。
    /// 客户端未初始化或 SDK 回调内访问客户端遇忙时返回错误。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::{LoginService, LoginStatus};
    ///
    /// fn show_progress(service: &LoginService) -> nim::Result<bool> {
    ///     let status = service.get_login_status()?;
    ///     Ok(matches!(status, LoginStatus::LoggingIn | LoginStatus::Reconnecting))
    /// }
    /// ```
    pub fn get_login_status(&self) -> Result<LoginStatus> {
        with_service(Self::read_login_status)
    }

    fn read_login_status() -> Result<LoginStatus> {
        let mut status = 0;
        // SAFETY: the lifecycle guard is held and status is writable for the call.
        check(unsafe { sys::nim_auth_service_get_login_status(&mut status) })?;
        Ok(status.into())
    }

    /// 读取 IM 连接状态。连接建立后还需完成账号认证，登录结果请看 [`Self::get_login_status`]。
    /// 客户端未初始化或 SDK 回调内访问客户端遇忙时返回错误。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::{ConnectStatus, LoginService};
    ///
    /// fn is_connected(service: &LoginService) -> nim::Result<bool> {
    ///     Ok(service.get_connect_status()? == ConnectStatus::Connected)
    /// }
    /// ```
    pub fn get_connect_status(&self) -> Result<ConnectStatus> {
        with_service(|| {
            let mut status = 0;
            check(unsafe { sys::nim_auth_service_get_connect_status(&mut status) })?;
            Ok(status.into())
        })
    }

    fn read<T: Default>(&self, f: impl FnOnce(*mut c_void) -> sys::Error) -> Result<T> {
        with_service(|| {
            let mut value = T::default();
            check(f(ptr(&mut value)))?;
            Ok(value)
        })
    }

    /// 读取 SDK 记录的最近登录账号，尚无记录时返回空字符串。
    /// 自动重连期间仍可能返回账号，是否已登录请看 [`Self::get_login_status`]。
    /// 客户端未初始化或 SDK 回调内访问客户端遇忙时返回错误。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::LoginService;
    ///
    /// fn last_account(service: &LoginService) -> nim::Result<Option<String>> {
    ///     let account = service.get_login_user()?;
    ///     Ok((!account.is_empty()).then_some(account))
    /// }
    /// ```
    pub fn get_login_user(&self) -> Result<String> {
        self.read(|user_data| unsafe {
            sys::nim_auth_service_get_login_user(Some(login_user), user_data)
        })
    }

    /// 读取当前账号在其他终端的登录列表快照。没有其他终端记录时返回空列表。
    /// 查询本端请使用 [`Self::get_current_login_client`]。客户端未初始化或 SDK 回调内访问客户端遇忙时返回错误。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::{LoginClientType, LoginService};
    ///
    /// fn other_devices(service: &LoginService) -> nim::Result<Vec<LoginClientType>> {
    ///     let clients = service.get_login_clients()?;
    ///     Ok(clients.iter().map(|client| client.r#type).collect())
    /// }
    /// ```
    pub fn get_login_clients(&self) -> Result<Vec<LoginClient>> {
        self.read(|user_data| unsafe {
            sys::nim_auth_service_get_login_clients(Some(login_client), user_data)
        })
    }

    /// 登录成功后读取本端的终端信息。SDK 尚无本端信息时返回 `Ok(None)`。
    /// 客户端未初始化或 SDK 回调内访问客户端遇忙时返回错误。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::LoginService;
    ///
    /// fn current_device_id(service: &LoginService) -> nim::Result<Option<String>> {
    ///     let client = service.get_current_login_client()?;
    ///     Ok(client.map(|c| c.client_id))
    /// }
    /// ```
    pub fn get_current_login_client(&self) -> Result<Option<LoginClient>> {
        self.read(|user_data| unsafe {
            sys::nim_auth_service_get_current_login_client(Some(current_login_client), user_data)
        })
    }

    /// 读取本端最近一次被踢下线的原因。没有记录或已重新登录成功时返回 `Ok(None)`。
    /// 客户端未初始化或 SDK 回调内访问客户端遇忙时返回错误。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::{KickedOfflineReason, LoginService};
    ///
    /// fn last_kick_reason(service: &LoginService) -> nim::Result<Option<KickedOfflineReason>> {
    ///     let detail = service.get_kicked_offline_detail()?;
    ///     Ok(detail.map(|d| d.reason))
    /// }
    /// ```
    pub fn get_kicked_offline_detail(&self) -> Result<Option<KickedOfflineDetail>> {
        self.read(|user_data| unsafe {
            sys::nim_auth_service_get_kicked_offline_detail(Some(kicked_offline_detail), user_data)
        })
    }

    /// 读取登录后各类数据的同步阶段。同步范围由 [`LoginOption::sync_level`] 决定。
    /// 没有任务记录时返回空列表。客户端未初始化或 SDK 回调内访问客户端遇忙时返回错误。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::{DataSyncState, DataSyncType, LoginService};
    ///
    /// fn main_sync_state(service: &LoginService) -> nim::Result<Option<DataSyncState>> {
    ///     let tasks = service.get_data_sync()?;
    ///     Ok(tasks.iter()
    ///         .find(|task| task.r#type == DataSyncType::Main)
    ///         .map(|task| task.state))
    /// }
    /// ```
    pub fn get_data_sync(&self) -> Result<Vec<DataSyncDetail>> {
        self.read(|user_data| unsafe {
            sys::nim_auth_service_get_data_sync(Some(data_sync_detail), user_data)
        })
    }

    /// 设置登录成功后断线重连的等待策略。传入 `Some(provider)` 替换已有策略，
    /// 传入 `None` 恢复 SDK 默认策略。设置成功返回 `Ok(())`。
    ///
    /// SDK 工作线程同步调用 `provider`，输入和返回值均以毫秒为单位，请立即返回。
    /// 客户端未初始化或 SDK 回调内访问客户端遇忙时返回错误。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::LoginService;
    ///
    /// fn configure_reconnect(service: &LoginService, custom: bool) -> nim::Result<()> {
    ///     if custom {
    ///         // Wait at least two seconds and respect longer SDK delays.
    ///         service.set_reconnect_delay_provider(Some(Box::new(|ms| ms.max(2_000))))
    ///     } else {
    ///         service.set_reconnect_delay_provider(None)
    ///     }
    /// }
    /// ```
    pub fn set_reconnect_delay_provider(
        &self,
        provider: Option<ReconnectDelayProvider>,
    ) -> Result<()> {
        with_service(|| unsafe {
            check(match provider {
                Some(provider) => sys::nim_auth_service_set_reconnect_delay_provider(
                    Some(reconnect_delay),
                    Some(release::<ReconnectDelayProvider>),
                    Box::into_raw(Box::new(provider)).cast(),
                ),
                None => sys::nim_auth_service_set_reconnect_delay_provider(None, None, null_mut()),
            })
        })
    }
}

// These output slots are borrowed only during the synchronous getter above.
unsafe extern "C" fn login_user(value: sys::StringView, user_data: *mut c_void) {
    *user_data.cast::<String>() = text(value);
}
unsafe extern "C" fn login_client(value: *const sys::LoginClient, user_data: *mut c_void) {
    (*user_data.cast::<Vec<LoginClient>>()).push(client_from(&*value));
}
unsafe extern "C" fn current_login_client(value: *const sys::LoginClient, user_data: *mut c_void) {
    *user_data.cast::<Option<LoginClient>>() = Some(client_from(&*value));
}
unsafe extern "C" fn kicked_offline_detail(
    value: *const sys::KickedOfflineDetail,
    user_data: *mut c_void,
) {
    *user_data.cast::<Option<KickedOfflineDetail>>() = Some(kicked_from(&*value));
}
unsafe extern "C" fn data_sync_detail(value: sys::DataSyncDetail, user_data: *mut c_void) {
    (*user_data.cast::<Vec<DataSyncDetail>>()).push(DataSyncDetail {
        r#type: value.r#type.into(),
        state: value.state.into(),
    });
}

type Providers = [Option<TokenProvider>; 2];

fn login_providers(
    token: Option<TokenProvider>,
    extension: Option<LoginExtensionProvider>,
) -> Option<sys::LoginProviders> {
    if token.is_none() && extension.is_none() {
        return None;
    }
    Some(sys::LoginProviders {
        token_provider: token
            .as_ref()
            .map(|_| credential::<0> as sys::LoginCredentialProvider),
        login_extension_provider: extension
            .as_ref()
            .map(|_| credential::<1> as sys::LoginCredentialProvider),
        user_data: Box::into_raw(Box::new([token, extension])).cast(),
        release: Some(release::<Providers>),
    })
}

unsafe extern "C" fn credential<const INDEX: usize>(
    account_id: sys::StringView,
    write: unsafe extern "C" fn(sys::StringView, *mut c_void),
    context: *mut c_void,
    user_data: *mut c_void,
) {
    callback(|| {
        if let Some(provider) = &(*user_data.cast::<Providers>())[INDEX] {
            if let Some(value) = provider(&text(account_id)) {
                write(value.as_str().into(), context);
            }
        }
    });
}
unsafe extern "C" fn reconnect_delay(delay: u32, user_data: *mut c_void) -> u32 {
    let mut result = delay;
    callback(|| result = (*user_data.cast::<ReconnectDelayProvider>())(delay));
    result
}

// C++ retains each allocation until the last native copy of its provider is released.
unsafe extern "C" fn release<T>(user_data: *mut c_void) {
    callback(|| drop(Box::from_raw(user_data.cast::<T>())));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn watching_status_requires_an_initialized_client() {
        assert!(matches!(
            LoginService.watch_status(),
            Err(Error { code: 191001, .. })
        ));
    }

    #[test]
    fn current_and_other_clients_use_distinct_output_types() {
        let mut current: Option<LoginClient> = None;
        let mut others: Vec<LoginClient> = Vec::new();
        let client = sys::LoginClient {
            r#type: 64,
            os: "macOS".into(),
            timestamp: 0,
            custom_tag: "".into(),
            custom_client_type: 0,
            client_id: "device".into(),
            client_ip: "".into(),
        };
        unsafe {
            current_login_client(&client, ptr(&mut current));
            login_client(&client, ptr(&mut others));
            login_client(&client, ptr(&mut others));
        }
        assert_eq!(current.unwrap().client_id, "device");
        assert_eq!(others.len(), 2);
        assert_eq!(others[1].os, "macOS");
    }

    #[test]
    fn overlapping_login_is_rejected_until_the_guard_is_dropped() {
        let first = LoginGuard::begin().unwrap();
        assert!(matches!(
            LoginGuard::begin(),
            Err(Error { code: 190002, .. })
        ));
        drop(first);
        assert!(LoginGuard::begin().is_ok());
    }

    #[test]
    fn token_and_extension_have_independent_callbacks_and_one_owner() {
        assert!(login_providers(None, None).is_none());
        let providers = login_providers(
            Some(Box::new(|user| Some(format!("token-{user}")))),
            Some(Box::new(|_| Some(String::new()))),
        )
        .unwrap();
        let mut result = String::new();
        unsafe {
            providers.token_provider.unwrap()(
                "user".into(),
                login_user,
                ptr(&mut result),
                providers.user_data,
            );
            assert_eq!(result, "token-user");
            providers.login_extension_provider.unwrap()(
                "user".into(),
                login_user,
                ptr(&mut result),
                providers.user_data,
            );
            assert_eq!(result, "");
            providers.release.unwrap()(providers.user_data);
        }
    }
}
