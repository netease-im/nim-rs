//! 请使用测试账号。登录成功后，同账号的其他终端可能下线。
use futures_executor::block_on;
use futures_util::{pin_mut, select, FutureExt, StreamExt};
use nim::*;
use std::{env, fs, process};

async fn session(account: &str, token: &str) -> Result<()> {
    let service = Client::login_service()?;
    let status = service.watch_status()?;
    let mut states = status.fuse();
    let mut details = service.subscribe_detail()?.fuse();
    let operation = sign_in_and_out(&service, account, token).fuse();
    pin_mut!(operation);
    loop {
        select! {
            state = states.select_next_some() => eprintln!("NIM login status {:?}", state?),
            event = details.select_next_some() => match event {
                Ok(LoginDetailEvent::ConnectStatus(state)) => eprintln!("NIM connect status {state:?}"),
                Ok(LoginDetailEvent::DataSync(kind, state, _)) => eprintln!("NIM sync {kind:?} {state:?}"),
                Ok(_) => {}
                Err(error) => eprintln!("NIM login detail error {}", error.code),
            },
            result = operation => return result,
        }
    }
}

async fn sign_in_and_out(service: &LoginService, account: &str, token: &str) -> Result<()> {
    let option = LoginOption {
        retry_count: 0,
        force_mode: false,
        sync_level: DataSyncLevel::Basic,
        route_config: RouteConfig {
            route_enabled: false,
            ..Default::default()
        },
        ..Default::default()
    };
    service.login(account, token, option).await?;
    eprintln!("NIM login succeeded");
    let checks = (|| -> Result<()> {
        eprintln!(
            "NIM account matches {}",
            service.get_login_user()? == account
        );
        eprintln!(
            "NIM current client present {}",
            service.get_current_login_client()?.is_some()
        );
        eprintln!("NIM client count {}", service.get_login_clients()?.len());
        eprintln!("NIM sync count {}", service.get_data_sync()?.len());
        Ok(())
    })();
    service.logout().await?;
    eprintln!("NIM logout succeeded");
    checks
}

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let app_key = env::var("NIM_APP_KEY")?;
    let account = env::var("NIM_ACCOUNT")?;
    let token = env::var("NIM_TOKEN")?;
    let dir = env::temp_dir().join(format!("nim-rs-login-{}", process::id()));
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(&dir)?;
    let result = Client::init(InitOption {
        app_key,
        app_data_path: dir.to_string_lossy().into_owned(),
        basic_option: BasicOption {
            enable_compass: false,
            sdk_log_level: SdkLogLevel::Fatal,
            ..Default::default()
        },
        ..Default::default()
    })
    .and_then(|()| {
        let result = block_on(session(&account, &token));
        let closed = Client::uninit();
        result.and(closed)
    });
    fs::remove_dir_all(dir)?;
    result.map_err(|e| format!("NIM error {}", e.code).into())
}
