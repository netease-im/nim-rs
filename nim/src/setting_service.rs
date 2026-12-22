use crate::*;
use listener::{dispatch, Subscribers};
pub(crate) static LISTENERS: Subscribers<SettingListener> = Subscribers::new();

pub(crate) fn setting_listener(user_data: *mut c_void) -> sys::SettingListener {
    sys::SettingListener {
        has_listener: Some(has_listener),
        on_team_message_mute_mode_changed: Some(on_team_message_mute_mode_changed),
        on_p2p_message_mute_mode_changed: Some(on_p2p_message_mute_mode_changed),
        on_push_mobile_on_desktop_online: Some(on_push_mobile_on_desktop_online),
        release: Some(listener::release_registration_id),
        user_data,
    }
}

unsafe extern "C" fn has_listener(event: i32, user_data: *mut c_void) -> u8 {
    let registration_id = *user_data.cast::<u64>();
    use sys::setting_event::*;
    listener::interested(&LISTENERS, registration_id, |l| match event {
        TEAM_MESSAGE_MUTE_MODE_CHANGED => l.on_team_message_mute_mode_changed.is_some(),
        P2P_MESSAGE_MUTE_MODE_CHANGED => l.on_p2p_message_mute_mode_changed.is_some(),
        PUSH_MOBILE_ON_DESKTOP_ONLINE => l.on_push_mobile_on_desktop_online.is_some(),
        _ => false,
    }) as u8
}

unsafe extern "C" fn on_team_message_mute_mode_changed(
    team_id: sys::StringView,
    team_type: i32,
    mute_mode: i32,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let team_id: String = text(team_id);
    let team_type: TeamType = TeamType::from(team_type);
    let mute_mode: TeamMessageMuteMode = TeamMessageMuteMode::from(mute_mode);
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_team_message_mute_mode_changed {
            f(&team_id, team_type, mute_mode);
        }
    });
}
unsafe extern "C" fn on_p2p_message_mute_mode_changed(
    account_id: sys::StringView,
    mute_mode: i32,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let account_id: String = text(account_id);
    let mute_mode: P2PMessageMuteMode = P2PMessageMuteMode::from(mute_mode);
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_p2p_message_mute_mode_changed {
            f(&account_id, mute_mode);
        }
    });
}
unsafe extern "C" fn on_push_mobile_on_desktop_online(need: u8, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    let need: bool = need != 0;
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_push_mobile_on_desktop_online {
            f(need);
        }
    });
}
unsafe extern "C" fn receive_string_team_message_mute_mode_map(
    value: *const sys::StringTeamMessageMuteModeMap,
    user_data: *mut c_void,
) {
    request::result(
        user_data,
        value.as_ref(),
        |value| -> BTreeMap<String, TeamMessageMuteMode> {
            slice(value.data, value.len)
                .iter()
                .map(|v| (text(v.key), TeamMessageMuteMode::from(v.value)))
                .collect()
        },
    );
}
impl SettingService {
    /// 订阅 [`SettingEvent`]。每次调用返回独立的有界事件流，丢弃流即退订。
    /// 客户端未初始化、实例失效或原生注册失败时返回错误。慢消费者处理见 [`EventStream`]。
    ///
    /// ```no_run
    /// use futures_util::StreamExt;
    /// use nim::{SettingService, SettingEvent, Result};
    ///
    /// async fn watch(service: &SettingService, mut handle: impl FnMut(SettingEvent)) -> Result<()> {
    ///     let mut events = service.subscribe()?;
    ///     while let Some(event) = events.next().await {
    ///         handle(event?);
    ///     }
    ///     Ok(())
    /// }
    /// ```
    pub fn subscribe(&self) -> Result<EventStream<SettingEvent>> {
        let (tx, stream) = event_stream::channel();
        let subscription = self.subscribe_listener(SettingListener::events(tx))?;
        Ok(stream.attach(subscription))
    }

    pub(crate) fn subscribe_listener(&self, listener: SettingListener) -> Result<Subscription> {
        unsafe {
            listener::subscribe_native(
                &LISTENERS,
                listener,
                setting_listener,
                sys::nim_setting_service_add_setting_listener,
                sys::nim_setting_service_remove_setting_listener,
                sys::nim_setting_service_release_setting_listener,
            )
        }
    }
    /// 获取会话消息免打扰状态
    /// - `conversation_id` 会话 ID
    ///
    /// 成功时返回会话是否已开启免打扰。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// fn get_conversation_mute_status(service: &SettingService, conversation_id: &str) -> Result<bool> {
    ///     service.get_conversation_mute_status(conversation_id)
    /// }
    /// ```
    pub fn get_conversation_mute_status(&self, conversation_id: &str) -> Result<bool> {
        with_service(|| {
            let mut result = 0;
            check(unsafe {
                sys::nim_setting_service_get_conversation_mute_status(
                    conversation_id.into(),
                    &mut result,
                )
            })?;
            Ok(result != 0)
        })
    }
    /// 设置群消息免打扰模式
    /// - `team_id` 群组 ID
    /// - `team_type` 群组类型
    /// - `mute_mode` 免打扰模式
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn set_team_message_mute_mode(service: &SettingService, team_id: &str, team_type: TeamType, mute_mode: TeamMessageMuteMode) -> Result<()> {
    ///     service.set_team_message_mute_mode(team_id, team_type, mute_mode).await
    /// }
    /// ```
    pub async fn set_team_message_mute_mode(
        &self,
        team_id: &str,
        team_type: TeamType,
        mute_mode: TeamMessageMuteMode,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            sys::nim_setting_service_set_team_message_mute_mode(
                team_id.into(),
                i32::from(team_type),
                i32::from(mute_mode),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 获取所有群消息免打扰模式。SDK 10.9.0 起支持。
    /// - `team_type` 群组类型
    ///
    /// 成功时返回 `BTreeMap<String, TeamMessageMuteMode>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_all_team_message_mute_mode(service: &SettingService, team_type: TeamType) -> Result<std::collections::BTreeMap<String, TeamMessageMuteMode>> {
    ///     service.get_all_team_message_mute_mode(team_type).await
    /// }
    /// ```
    pub async fn get_all_team_message_mute_mode(
        &self,
        team_type: TeamType,
    ) -> Result<BTreeMap<String, TeamMessageMuteMode>> {
        request::send(|failure, user_data| unsafe {
            sys::nim_setting_service_get_all_team_message_mute_mode(
                i32::from(team_type),
                Some(receive_string_team_message_mute_mode_map),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 获取群消息免打扰模式
    /// - `team_id` 群组 ID
    /// - `team_type` 群组类型
    ///
    /// 成功时返回群消息免打扰模式。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// fn get_team_message_mute_mode(service: &SettingService, team_id: &str, team_type: TeamType) -> Result<TeamMessageMuteMode> {
    ///     service.get_team_message_mute_mode(team_id, team_type)
    /// }
    /// ```
    pub fn get_team_message_mute_mode(
        &self,
        team_id: &str,
        team_type: TeamType,
    ) -> Result<TeamMessageMuteMode> {
        with_service(|| {
            let mut result = 0;
            check(unsafe {
                sys::nim_setting_service_get_team_message_mute_mode(
                    team_id.into(),
                    i32::from(team_type),
                    &mut result,
                )
            })?;
            Ok(TeamMessageMuteMode::from(result))
        })
    }
    /// 设置点对点消息免打扰模式
    /// - `account_id` 账号
    /// - `mute_mode` 免打扰模式
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn set_p2p_message_mute_mode(service: &SettingService, account_id: &str, mute_mode: P2PMessageMuteMode) -> Result<()> {
    ///     service.set_p2p_message_mute_mode(account_id, mute_mode).await
    /// }
    /// ```
    pub async fn set_p2p_message_mute_mode(
        &self,
        account_id: &str,
        mute_mode: P2PMessageMuteMode,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            sys::nim_setting_service_set_p2p_message_mute_mode(
                account_id.into(),
                i32::from(mute_mode),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 获取点对点消息免打扰模式
    /// - `account_id` 账号
    ///
    /// 成功时返回单聊消息免打扰模式。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// fn get_p2p_message_mute_mode(service: &SettingService, account_id: &str) -> Result<P2PMessageMuteMode> {
    ///     service.get_p2p_message_mute_mode(account_id)
    /// }
    /// ```
    pub fn get_p2p_message_mute_mode(&self, account_id: &str) -> Result<P2PMessageMuteMode> {
        with_service(|| {
            let mut result = 0;
            check(unsafe {
                sys::nim_setting_service_get_p2p_message_mute_mode(account_id.into(), &mut result)
            })?;
            Ok(P2PMessageMuteMode::from(result))
        })
    }
    /// 获取点对点消息免打扰列表
    ///
    /// 成功时返回 `Vec<String>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_p2p_message_mute_list(service: &SettingService) -> Result<Vec<String>> {
    ///     service.get_p2p_message_mute_list().await
    /// }
    /// ```
    pub async fn get_p2p_message_mute_list(&self) -> Result<Vec<String>> {
        request::send(|failure, user_data| unsafe {
            sys::nim_setting_service_get_p2p_message_mute_list(
                Some(request::strings),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 设置当桌面端在线时, 移动端是否需要推送
    /// - `need` 是否需要推送
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn set_push_mobile_on_desktop_online(service: &SettingService, need: bool) -> Result<()> {
    ///     service.set_push_mobile_on_desktop_online(need).await
    /// }
    /// ```
    pub async fn set_push_mobile_on_desktop_online(&self, need: bool) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            sys::nim_setting_service_set_push_mobile_on_desktop_online(
                u8::from(need),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 获取当桌面端在线时, 移动端是否需要推送
    ///
    /// 成功时返回 `bool`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_push_mobile_on_desktop_online(service: &SettingService) -> Result<bool> {
    ///     service.get_push_mobile_on_desktop_online().await
    /// }
    /// ```
    pub async fn get_push_mobile_on_desktop_online(&self) -> Result<bool> {
        request::send(|failure, user_data| unsafe {
            sys::nim_setting_service_get_push_mobile_on_desktop_online(
                Some(request::boolean),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 设置免打扰与详情显示
    /// - `config` 免打扰开关、起止时刻及推送详情显示设置。
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn set_dnd_config(service: &SettingService, config: &DndConfig) -> Result<()> {
    ///     service.set_dnd_config(config).await
    /// }
    /// ```
    pub async fn set_dnd_config(&self, config: &DndConfig) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_setting_service_set_dnd_config(
                &config.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 读取免打扰与详情显示接口
    /// 当前用户数据库不可用时返回 190002。重连期间数据库仍可用时可以读取。
    ///
    /// 成功时返回当前免打扰配置。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// fn get_dnd_config(service: &SettingService) -> Result<DndConfig> {
    ///     service.get_dnd_config()
    /// }
    /// ```
    pub fn get_dnd_config(&self) -> Result<DndConfig> {
        with_service(|| {
            let mut result = sys::DndConfig::default();
            check(unsafe { sys::nim_setting_service_get_dnd_config(&mut result) })?;
            Ok(unsafe { DndConfig::from_raw(&result) })
        })
    }
}
