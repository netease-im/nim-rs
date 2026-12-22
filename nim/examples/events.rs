//! 离线示例。无需账号，初始化后观察登录状态和消息，关闭 SDK 并等待订阅结束。
use futures_executor::block_on;
use futures_util::{FutureExt, StreamExt};
use nim::*;
use std::{env, fs, future::Future};

fn observe() -> Result<impl Future<Output = Result<()>>> {
    let service = Client::login_service()?;
    let mut status = service.watch_status()?;
    let mut login = service.subscribe()?;
    let mut messages = Client::message_service()?.subscribe_received()?;

    let initial = block_on(status.next()).transpose()?;
    assert_eq!(initial, Some(LoginStatus::LoggedOut));
    assert!(status.next().now_or_never().is_none());
    assert!(login.next().now_or_never().is_none());
    assert!(messages.next().now_or_never().is_none());
    eprintln!("NIM initial status {initial:?}");

    Ok(async move {
        while let Some(event) = login.next().await {
            if let LoginEvent::LoginStatus(state) = event? {
                eprintln!("NIM login status {state:?}");
            }
        }
        while let Some(batch) = messages.next().await {
            eprintln!("NIM received {} messages", batch?.len());
        }
        assert!(status.next().await.is_none());
        Ok(())
    })
}

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let dir = env::temp_dir().join(format!("nim-rs-events-{}", std::process::id()));
    fs::create_dir(&dir)?;
    let result = Client::init(InitOption {
        app_key: "offline-test".into(),
        app_data_path: dir.to_string_lossy().into_owned(),
        basic_option: BasicOption {
            enable_compass: false,
            sdk_log_level: SdkLogLevel::Fatal,
            ..Default::default()
        },
        ..Default::default()
    })
    .and_then(|()| {
        let drain = observe();
        Client::uninit()?;
        block_on(drain?)
    });
    fs::remove_dir_all(dir)?;
    result?;
    eprintln!("NIM event streams closed");
    Ok(())
}
