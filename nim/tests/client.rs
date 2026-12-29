use futures_executor::block_on;
use nim::*;
use std::{env, fs, process};

#[cfg(target_os = "macos")]
#[test]
fn client_runs_outside_cargo() {
    let dir = env::temp_dir().join(format!("nim-rs-detached-test-{}", process::id()));
    fs::create_dir(&dir).unwrap();
    let executable = dir.join("client");
    fs::copy(env::current_exe().unwrap(), &executable).unwrap();
    let output = process::Command::new(&executable)
        .args([
            "--include-ignored",
            "--exact",
            "offline_login_and_client_lifecycle",
        ])
        .env_clear()
        .env("TMPDIR", &dir)
        .current_dir(&dir)
        .output()
        .unwrap();
    let remaining = fs::read_dir(&dir).unwrap().count();
    fs::remove_dir_all(dir).unwrap();
    assert!(
        output.status.success(),
        "{}\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(remaining, 1, "the temporary SDK should be removed on exit");
}

#[test]
#[ignore = "requires the native NIM SDK on the library search path"]
fn offline_login_and_client_lifecycle() {
    let dir = env::temp_dir().join(format!("nim-rs-test-{}", process::id()));
    fs::create_dir(&dir).unwrap();
    assert!(Client::login_service().is_err());
    assert!(Client::conversation_service().is_err());
    assert!(Client::local_conversation_service().is_err());
    assert!(Client::conversation_group_service().is_err());
    assert!(Client::message_service().is_err());
    assert!(Client::notification_service().is_err());
    assert!(Client::storage_service().is_err());
    assert!(Client::team_service().is_err());
    assert!(Client::setting_service().is_err());
    assert!(Client::user_service().is_err());
    assert!(Client::friend_service().is_err());
    assert!(Client::ai_service().is_err());
    assert!(Client::signalling_service().is_err());
    assert!(Client::subscription_service().is_err());
    assert!(Client::passthrough_service().is_err());
    assert!(Client::statistics_service().is_err());
    assert!(Client::topic_service().is_err());
    let option = InitOption {
        app_key: "offline-test".into(),
        app_data_path: dir.to_str().unwrap().into(),
        basic_option: BasicOption {
            enable_compass: false,
            sdk_log_level: SdkLogLevel::Fatal,
            ..Default::default()
        },
        ..Default::default()
    };
    Client::init(option.clone()).unwrap();
    assert_eq!(Client::init(option.clone()).unwrap_err().code, 191001);
    assert_eq!(Client::update_app_key("").unwrap_err().code, 191004);
    assert_eq!(Client::update_app_key("bad\0key").unwrap_err().code, 191004);
    Client::update_app_key("offline-test-updated").unwrap();
    let service = Client::login_service().unwrap();
    assert!(Client::conversation_service().is_err());
    assert!(Client::conversation_group_service().is_err());
    assert!(Client::local_conversation_service().is_ok());
    let statistics = Client::statistics_service().unwrap();
    let watch = statistics.subscribe().unwrap();
    drop(watch);
    let _infos = block_on(statistics.get_database_infos()).unwrap();
    let proxy = Client::passthrough_service().unwrap();
    let invalid = ProxyRequest {
        method: ProxyRequestMethod::Post,
        ..Default::default()
    };
    assert_eq!(
        block_on(proxy.http_proxy(invalid)).unwrap_err().code,
        191004
    );
    let subscriptions = Client::subscription_service().unwrap();
    assert_eq!(
        block_on(subscriptions.subscribe_user_status(Default::default()))
            .unwrap_err()
            .code,
        191004
    );
    let login = service.subscribe().unwrap();
    let detail = service.subscribe_detail().unwrap();

    let error = block_on(service.login("", "", LoginOption::default())).unwrap_err();
    assert_eq!(error.code, 191004);
    assert!(!error.desc.is_empty());
    assert!(!error.detail.is_empty());
    assert_eq!(block_on(service.logout()).unwrap_err().code, 190002);
    assert_eq!(
        block_on(service.get_chatroom_link_address(""))
            .unwrap_err()
            .code,
        191004
    );
    service
        .set_reconnect_delay_provider(Some(Box::new(|delay| delay)))
        .unwrap();
    service.set_reconnect_delay_provider(None).unwrap();
    assert_eq!(service.get_login_status().unwrap(), LoginStatus::LoggedOut);
    assert_eq!(
        service.get_connect_status().unwrap(),
        ConnectStatus::Disconnected
    );
    assert!(service.get_login_user().unwrap().is_empty());
    assert!(service.get_login_clients().unwrap().is_empty());
    assert!(service.get_current_login_client().unwrap().is_none());
    assert!(service.get_kicked_offline_detail().unwrap().is_none());
    assert!(service.get_data_sync().unwrap().is_empty());

    drop(login);
    drop(detail);
    Client::uninit().unwrap();
    assert!(service.get_login_status().is_err());
    assert_eq!(Client::uninit().unwrap_err().code, 191001);
    assert_eq!(service.subscribe().unwrap_err().code, 191001);
    assert_eq!(service.subscribe_detail().unwrap_err().code, 191001);
    assert_eq!(
        block_on(statistics.get_database_infos()).unwrap_err().code,
        191001
    );
    Client::init(option).unwrap();
    assert_eq!(service.get_login_status().unwrap(), LoginStatus::LoggedOut);
    drop(service.subscribe().unwrap());
    Client::uninit().unwrap();
    fs::remove_dir_all(dir).unwrap();
}
