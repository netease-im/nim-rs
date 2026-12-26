use crate::*;
use nim_sys::StringView;

static CLOUD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
impl Client {
    /// 加载原生 SDK 并使用 `option` 初始化客户端。成功后即可获取各项 IM 服务。
    ///
    /// 请提供应用的 [`InitOption::app_key`] 和可写的 [`InitOption::app_data_path`]。
    /// 同一进程内只需初始化一次。需要更改配置时，先调用 [`Self::uninit`]。
    ///
    /// # 错误
    ///
    /// 重复初始化返回 [`ErrorCode::Misuse`]。原生库加载失败、
    /// 配置无效或数据目录不可用时返回相应的 [`Error`]。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::{Client, InitOption};
    ///
    /// fn start(app_key: String, data_dir: String) -> nim::Result<()> {
    ///     Client::init(InitOption {
    ///         app_key,
    ///         app_data_path: data_dir,
    ///         ..Default::default()
    ///     })
    /// }
    /// ```
    pub fn init(option: InitOption) -> Result<()> {
        let mut active = active()?;
        if *active {
            return Err(Error::new(ErrorCode::Misuse, "client already initialized"));
        }
        option.with_raw(|raw| check(unsafe { sys::nim_client_init(raw) }))?;
        CLOUD.store(
            option.basic_option.enable_cloud_conversation,
            Ordering::Relaxed,
        );
        *active = true;
        Ok(())
    }

    /// 将当前应用切换到 `app_key`，保留其他初始化配置。已登录时请先登出。
    ///
    /// # 错误
    ///
    /// 客户端未初始化时返回 191001，已登录时返回 190002，空字符串或含 NUL 的值返回 191004。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::Client;
    ///
    /// // Call after initialization while signed out.
    /// fn switch_app(new_app_key: &str) -> nim::Result<()> {
    ///     Client::update_app_key(new_app_key)
    /// }
    /// ```
    pub fn update_app_key(app_key: &str) -> Result<()> {
        with_service(|| check(unsafe { sys::nim_client_update_app_key(app_key.into()) }))
    }

    /// 获取当前进程的登录服务。
    ///
    /// # 错误
    ///
    /// 尚未初始化时返回 191001。在 SDK 回调中遇到其他操作正占用客户端时返回 190002。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::{Client, LoginStatus};
    ///
    /// // Call after Client::init succeeds.
    /// fn is_logged_in() -> nim::Result<bool> {
    ///     let service = Client::login_service()?;
    ///     Ok(service.get_login_status()? == LoginStatus::LoggedIn)
    /// }
    /// ```
    pub fn login_service() -> Result<LoginService> {
        with_service(|| Ok(LoginService))
    }

    /// 关闭客户端并释放服务、监听订阅和未完成的请求。需要正常登出时请先等待
    /// [`LoginService::logout`] 完成。关闭后调用 IM 服务会返回未初始化错误。
    ///
    /// # 错误
    ///
    /// 尚未初始化、重复关闭或从 SDK 回调线程调用时返回 191001。
    /// 原生清理失败时返回 SDK 错误。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::Client;
    ///
    /// // Sign out and stop using all services before shutdown.
    /// fn shutdown() -> nim::Result<()> {
    ///     Client::uninit()
    /// }
    /// ```
    pub fn uninit() -> Result<()> {
        if IN_CALLBACK.get() {
            return Err(Error::new(
                ErrorCode::Misuse,
                "cannot uninit in SDK callback",
            ));
        }
        let mut active = active()?;
        if !*active {
            return Err(Error::new(ErrorCode::Misuse, "client not initialized"));
        }
        check(unsafe { sys::nim_client_uninit() })?;
        *active = false;
        listener::clear_listeners();
        Ok(())
    }
}

impl TransportLayerSecurityOption {
    fn raw(&self) -> sys::TransportLayerSecurityOption {
        sys::TransportLayerSecurityOption {
            ssl_connection: self.ssl_connection as u8,
            allow_self_signed_cert: self.allow_self_signed_cert as u8,
            skip_host_cert_check: self.skip_host_cert_check as u8,
            client_ca_file_path: optional_view(self.client_ca_file_path.as_deref()),
        }
    }
}

impl LinkArrangementRule {
    fn raw(&self) -> sys::LinkArrangementRule {
        sys::LinkArrangementRule {
            r#type: i32::from(self.r#type),
            count: self.count,
        }
    }
}

impl LinkOption {
    fn raw(&self, rules: &[sys::LinkArrangementRule]) -> sys::LinkOption {
        sys::LinkOption {
            link_timeout: self.link_timeout,
            protocol_timeout: self.protocol_timeout,
            hand_shake_type: self.handshake_type as i32,
            asymmetric_encryption_algorithm: self.asymmetric_encryption_algorithm as i32,
            symmetric_encryption_algorithm: self.symmetric_encryption_algorithm as i32,
            link_arrangement_rules: rules.into(),
            tls_option: self.tls_option.raw(),
        }
    }
}

impl FcsOption {
    fn raw(&self) -> sys::FcsOption {
        sys::FcsOption {
            fcs_auth_type: self.fcs_auth_type as i32,
            custom_auth_refer: StringView::from(self.custom_auth_refer.as_str()),
            custom_auth_ua: StringView::from(self.custom_auth_ua.as_str()),
            ssl_verify: self.ssl_verify as u8,
        }
    }
}

impl PrivateServerOption {
    fn raw(&self, addresses: &[StringView], hosts: &[StringView]) -> sys::PrivateServerOption {
        sys::PrivateServerOption {
            ip_protocol_version: self.ip_protocol_version as i32,
            lbs_addresses: addresses.into(),
            nos_lbs_address: StringView::from(self.nos_lbs_address.as_str()),
            default_link_address: StringView::from(self.default_link_address.as_str()),
            default_link_address_ipv6: StringView::from(self.default_link_address_ipv6.as_str()),
            default_nos_upload_address: StringView::from(self.default_nos_upload_address.as_str()),
            default_nos_upload_host: StringView::from(self.default_nos_upload_host.as_str()),
            nos_download_address: StringView::from(self.nos_download_address.as_str()),
            nos_accelerate_hosts: hosts.into(),
            nos_accelerate_address: StringView::from(self.nos_accelerate_address.as_str()),
            nos_accelerate_enabled: self.nos_accelerate_enabled as u8,
            nos_max_upload_part_size: self.nos_max_upload_part_size,
            probe_ipv4_url: StringView::from(self.probe_ipv4_url.as_str()),
            probe_ipv6_url: StringView::from(self.probe_ipv6_url.as_str()),
            asymmetric_encryption_key_a: StringView::from(
                self.asymmetric_encryption_key_a.as_str(),
            ),
            asymmetric_encryption_key_b: StringView::from(
                self.asymmetric_encryption_key_b.as_str(),
            ),
            asymmetric_encryption_key_version: self.asymmetric_encryption_key_version,
        }
    }
}

impl DatabaseOption {
    fn raw(&self) -> sys::DatabaseOption {
        sys::DatabaseOption {
            encryption_key: StringView::from(self.encryption_key.as_str()),
            enable_backup: self.enable_backup as u8,
            enable_restore: self.enable_restore as u8,
            backup_folder: StringView::from(self.backup_folder.as_str()),
            sqlcipher_version: self.sql_cipher_version as i32,
            backup_interval_time_in_seconds: self.backup_interval_time_in_seconds,
        }
    }
}

impl BasicOption {
    fn raw(&self) -> sys::BasicOption {
        sys::BasicOption {
            use_https: self.use_https as u8,
            use_httpdns: self.use_httpdns as u8,
            enable_cloud_conversation: self.enable_cloud_conversation as u8,
            enable_cloud_friend_add_application: self.enable_cloud_friend_add_application as u8,
            enable_cloud_team_join_action_info: self.enable_cloud_team_join_action_info as u8,
            enable_conversation_incremental_sync_notify: self
                .enable_conversation_incremental_sync_notify
                as u8,
            custom_client_type: self.custom_client_type,
            custom_tag: StringView::from(self.custom_tag.as_str()),
            log_max_size: self.log_max_size,
            log_reserve_days: self.log_reserve_days,
            sdk_log_level: self.sdk_log_level as i32,
            customize_log_collection_directory: optional_view(
                self.customize_log_collection_directory.as_deref(),
            ),
            disable_app_nap: self.disable_app_nap as u8,
            enable_compass: self.enable_compass as u8,
            team_notification_badge: self.team_notification_badge as u8,
            reduce_unread_on_message_recall: self.reduce_unread_on_message_recall as u8,
            conversation_snapshot: self.conversation_snapshot as u8,
            compass_data_endpoint: optional_view(self.compass_data_endpoint.as_deref()),
            ab_test_endpoint: optional_view(self.ab_test_endpoint.as_deref()),
        }
    }
}

impl RouteConfig {
    pub(crate) fn raw(&self) -> sys::RouteConfig {
        sys::RouteConfig {
            route_enabled: self.route_enabled as u8,
            route_environment: optional_view(self.route_environment.as_deref()),
        }
    }
}

impl InitOption {
    // All borrowed strings and descriptor arrays live through the synchronous init call.
    pub(crate) fn with_raw<R>(&self, f: impl FnOnce(&sys::InitOption) -> R) -> R {
        let rules: Vec<_> = self
            .link_option
            .link_arrangement_rules
            .iter()
            .map(LinkArrangementRule::raw)
            .collect();
        let texts = |items: &[String]| {
            items
                .iter()
                .map(|v| StringView::from(v.as_str()))
                .collect::<Vec<_>>()
        };
        let private = self.private_server_option.as_ref();
        let addresses = private.map(|v| texts(&v.lbs_addresses)).unwrap_or_default();
        let hosts = private
            .map(|v| texts(&v.nos_accelerate_hosts))
            .unwrap_or_default();
        let private = private.map(|v| v.raw(&addresses, &hosts));
        f(&sys::InitOption {
            appkey: StringView::from(self.app_key.as_str()),
            app_data_path: StringView::from(self.app_data_path.as_str()),
            basic_option: self.basic_option.raw(),
            link_option: self.link_option.raw(&rules),
            database_option: self.database_option.raw(),
            fcs_option: self.fcs_option.raw(),
            route_config: self.route_config.raw(),
            private_server_option: private
                .as_ref()
                .map_or(std::ptr::null(), std::ptr::from_ref),
            app_service_region: self.app_service_region as i32,
        })
    }
}

impl Client {
    /// 获取云端会话服务。未初始化返回 191001，回调中客户端正忙时返回 190002。需在初始化时开启 enable_cloud_conversation，否则返回 191001。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// fn get() -> nim::Result<nim::ConversationService> {
    ///     nim::Client::conversation_service()
    /// }
    /// ```
    pub fn conversation_service() -> Result<ConversationService> {
        let active = active()?;
        if !*active || !CLOUD.load(Ordering::Relaxed) {
            return Err(Error::new(
                ErrorCode::Misuse,
                "cloud conversations unavailable",
            ));
        }
        Ok(ConversationService)
    }
    /// 获取本地会话服务。未初始化返回 191001，回调中客户端正忙时返回 190002。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// fn get() -> nim::Result<nim::LocalConversationService> {
    ///     nim::Client::local_conversation_service()
    /// }
    /// ```
    pub fn local_conversation_service() -> Result<LocalConversationService> {
        with_service(|| Ok(LocalConversationService))
    }
    /// 获取会话分组服务。未初始化返回 191001，回调中客户端正忙时返回 190002。需在初始化时开启 enable_cloud_conversation，否则返回 191001。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// fn get() -> nim::Result<nim::ConversationGroupService> {
    ///     nim::Client::conversation_group_service()
    /// }
    /// ```
    pub fn conversation_group_service() -> Result<ConversationGroupService> {
        let active = active()?;
        if !*active || !CLOUD.load(Ordering::Relaxed) {
            return Err(Error::new(
                ErrorCode::Misuse,
                "cloud conversations unavailable",
            ));
        }
        Ok(ConversationGroupService)
    }
    /// 获取消息服务。未初始化返回 191001，回调中客户端正忙时返回 190002。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// fn get() -> nim::Result<nim::MessageService> {
    ///     nim::Client::message_service()
    /// }
    /// ```
    pub fn message_service() -> Result<MessageService> {
        with_service(|| Ok(MessageService))
    }
    /// 获取通知服务。未初始化返回 191001，回调中客户端正忙时返回 190002。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// fn get() -> nim::Result<nim::NotificationService> {
    ///     nim::Client::notification_service()
    /// }
    /// ```
    pub fn notification_service() -> Result<NotificationService> {
        with_service(|| Ok(NotificationService))
    }
    /// 获取文件存储服务。未初始化返回 191001，回调中客户端正忙时返回 190002。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// fn get() -> nim::Result<nim::StorageService> {
    ///     nim::Client::storage_service()
    /// }
    /// ```
    pub fn storage_service() -> Result<StorageService> {
        with_service(|| Ok(StorageService(None)))
    }
    /// 获取群组服务。未初始化返回 191001，回调中客户端正忙时返回 190002。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// fn get() -> nim::Result<nim::TeamService> {
    ///     nim::Client::team_service()
    /// }
    /// ```
    pub fn team_service() -> Result<TeamService> {
        with_service(|| Ok(TeamService))
    }
    /// 获取设置服务。未初始化返回 191001，回调中客户端正忙时返回 190002。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// fn get() -> nim::Result<nim::SettingService> {
    ///     nim::Client::setting_service()
    /// }
    /// ```
    pub fn setting_service() -> Result<SettingService> {
        with_service(|| Ok(SettingService))
    }
    /// 获取用户资料服务。未初始化返回 191001，回调中客户端正忙时返回 190002。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// fn get() -> nim::Result<nim::UserService> {
    ///     nim::Client::user_service()
    /// }
    /// ```
    pub fn user_service() -> Result<UserService> {
        with_service(|| Ok(UserService))
    }
    /// 获取好友服务。未初始化返回 191001，回调中客户端正忙时返回 190002。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// fn get() -> nim::Result<nim::FriendService> {
    ///     nim::Client::friend_service()
    /// }
    /// ```
    pub fn friend_service() -> Result<FriendService> {
        with_service(|| Ok(FriendService))
    }
    /// 获取AI服务。未初始化返回 191001，回调中客户端正忙时返回 190002。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// fn get() -> nim::Result<nim::AIService> {
    ///     nim::Client::ai_service()
    /// }
    /// ```
    pub fn ai_service() -> Result<AIService> {
        with_service(|| Ok(AIService))
    }
    /// 获取信令服务。未初始化返回 191001，回调中客户端正忙时返回 190002。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// fn get() -> nim::Result<nim::SignallingService> {
    ///     nim::Client::signalling_service()
    /// }
    /// ```
    pub fn signalling_service() -> Result<SignallingService> {
        with_service(|| Ok(SignallingService))
    }
    /// 获取统计服务。未初始化返回 191001，回调中客户端正忙时返回 190002。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// fn get() -> nim::Result<nim::StatisticsService> {
    ///     nim::Client::statistics_service()
    /// }
    /// ```
    pub fn statistics_service() -> Result<StatisticsService> {
        with_service(|| Ok(StatisticsService))
    }
    /// 获取话题服务。未初始化返回 191001，回调中客户端正忙时返回 190002。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// fn get() -> nim::Result<nim::TopicService> {
    ///     nim::Client::topic_service()
    /// }
    /// ```
    pub fn topic_service() -> Result<TopicService> {
        with_service(|| Ok(TopicService))
    }
    /// 获取透传服务。未初始化返回 191001，回调中客户端正忙时返回 190002。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// fn get() -> nim::Result<nim::PassthroughService> {
    ///     nim::Client::passthrough_service()
    /// }
    /// ```
    pub fn passthrough_service() -> Result<PassthroughService> {
        with_service(|| Ok(PassthroughService))
    }
    /// 获取用户状态订阅服务。未初始化返回 191001，回调中客户端正忙时返回 190002。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// fn get() -> nim::Result<nim::SubscriptionService> {
    ///     nim::Client::subscription_service()
    /// }
    /// ```
    pub fn subscription_service() -> Result<SubscriptionService> {
        with_service(|| Ok(SubscriptionService))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_native_configuration() {
        InitOption::default().with_raw(|raw| {
            assert_eq!(raw.basic_option.log_max_size, 50 * 1024 * 1024);
            assert_eq!(raw.basic_option.log_reserve_days, 30);
            assert_eq!(raw.basic_option.team_notification_badge, 0);
            assert_eq!(raw.link_option.link_timeout, 5000);
            assert_eq!(raw.link_option.protocol_timeout, 30000);
            assert_eq!(raw.link_option.tls_option.ssl_connection, 1);
            assert_eq!(raw.link_option.tls_option.skip_host_cert_check, 0);
            assert_eq!(raw.database_option.enable_backup, 1);
            assert_eq!(raw.fcs_option.ssl_verify, 1);
            assert_eq!(raw.route_config.route_enabled, 1);
            assert!(raw.private_server_option.is_null());
        });
    }

    #[test]
    fn tcp_sm4_modes_match_native_values() {
        use SymmetricEncryptionAlgorithm::{Sm4, Sm4Cbc, Sm4Gcm};
        for (algorithm, expected) in [(Sm4, 4), (Sm4Cbc, 128), (Sm4Gcm, 256)] {
            let link = LinkOption {
                symmetric_encryption_algorithm: algorithm,
                ..Default::default()
            };
            let raw = link.raw(&[]);
            assert_eq!(raw.hand_shake_type, 0);
            assert_eq!(raw.symmetric_encryption_algorithm, expected);
        }
    }

    #[test]
    fn optional_strings_preserve_missing_empty_and_utf8() {
        for value in [
            None,
            Some(""),
            Some("staging"),
            Some("test\u{a0}environment"),
        ] {
            let mut option = InitOption::default();
            option.link_option.tls_option.client_ca_file_path = value.map(str::to_owned);
            option.basic_option.customize_log_collection_directory = value.map(str::to_owned);
            option.basic_option.compass_data_endpoint = value.map(str::to_owned);
            option.basic_option.ab_test_endpoint = value.map(str::to_owned);
            option.route_config.route_environment = value.map(str::to_owned);
            option.with_raw(|raw| {
                for view in [
                    raw.link_option.tls_option.client_ca_file_path,
                    raw.basic_option.customize_log_collection_directory,
                    raw.basic_option.compass_data_endpoint,
                    raw.basic_option.ab_test_endpoint,
                    raw.route_config.route_environment,
                ] {
                    assert_eq!(view.data.is_null(), value.is_none());
                    assert_eq!(view.len, value.unwrap_or_default().len());
                    if let Some(expected) = value {
                        // The borrowed option is alive throughout with_raw.
                        assert_eq!(unsafe { text(view) }, expected);
                    }
                }
            });
        }
    }

    #[test]
    fn preserves_explicit_flags_and_nested_lists_during_init() {
        assert!(PrivateServerOption::default().nos_accelerate_enabled);
        let option = InitOption {
            basic_option: BasicOption {
                team_notification_badge: true,
                ..Default::default()
            },
            link_option: LinkOption {
                link_arrangement_rules: vec![LinkArrangementRule {
                    r#type: ConnectionType::Tls,
                    count: 2,
                }],
                ..Default::default()
            },
            private_server_option: Some(PrivateServerOption {
                lbs_addresses: vec!["[::1]".into()],
                nos_accelerate_enabled: false,
                ..Default::default()
            }),
            ..Default::default()
        };
        option.with_raw(|raw| {
            assert_eq!(raw.basic_option.team_notification_badge, 1);
            assert_eq!(raw.link_option.link_arrangement_rules.len, 1);
            // with_raw owns these buffers for the duration of this callback.
            unsafe {
                let rule = &*raw.link_option.link_arrangement_rules.data;
                assert_eq!(rule.r#type, i32::from(ConnectionType::Tls));
                assert_eq!(rule.count, 2);
                let private = &*raw.private_server_option;
                assert_eq!(private.lbs_addresses.len, 1);
                assert_eq!((*private.lbs_addresses.data).len, 5);
                assert_eq!(private.nos_accelerate_enabled, 0);
                assert_eq!(private.nos_max_upload_part_size, 4 * 1024 * 1024);
            }
        });
    }
}
