use futures_core::Stream;
use futures_util::{FutureExt, StreamExt};
use nim::*;

fn check_closed<T>(mut stream: impl Stream<Item = Result<T>> + Send + Unpin) {
    assert!(matches!(stream.next().now_or_never(), Some(None)));
}

#[test]
#[ignore = "requires the native NIM SDK on the library search path"]
fn retained_streams_end_when_their_sdk_shuts_down() -> Result<()> {
    let dir = std::env::temp_dir().join(format!("nim-streams-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    Client::init(InitOption {
        app_key: "offline-test".into(),
        app_data_path: dir.to_string_lossy().into_owned(),
        basic_option: BasicOption {
            enable_compass: false,
            sdk_log_level: SdkLogLevel::Fatal,
            ..Default::default()
        },
        ..Default::default()
    })?;
    let login = Client::login_service()?;
    let messages = Client::message_service()?;
    let mut status = login.watch_status()?;
    assert_eq!(status.current()?, Some(LoginStatus::LoggedOut));
    assert!(matches!(
        status.next().now_or_never(),
        Some(Some(Ok(LoginStatus::LoggedOut)))
    ));
    assert!(status.next().now_or_never().is_none());
    let events = login.subscribe()?;
    let details = login.subscribe_detail()?;
    let all = messages.subscribe()?;
    let mut batches = messages.subscribe_received()?;
    drop(messages.subscribe_received()?);
    assert!(batches.next().now_or_never().is_none());
    Client::uninit()?;
    assert!(matches!(status.next().now_or_never(), Some(None)));
    check_closed::<LoginEvent>(events);
    check_closed::<LoginDetailEvent>(details);
    check_closed::<MessageEvent>(all);
    check_closed::<Vec<Message>>(batches);
    std::fs::remove_dir_all(dir).unwrap();
    Ok(())
}
