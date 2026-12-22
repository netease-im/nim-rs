use nim::*;

#[test]
fn login_status_preserves_new_native_values() {
    use LoginStatus::*;
    assert_eq!(LoginStatus::from(1), LoggedIn);
    assert_eq!(LoginStatus::from(999), Unrecognized(999));
    assert_eq!(i32::from(Unrecognized(999)), 999);
    assert_eq!(i32::from(Reconnecting), 3);
}

#[test]
fn connection_type_preserves_new_native_values() {
    use ConnectionType::*;
    assert_eq!(ConnectionType::from(0), Unknown);
    assert_eq!(ConnectionType::from(4), Tls);
    assert_eq!(ConnectionType::from(999), Unrecognized(999));
    assert_eq!(i32::from(Unrecognized(999)), 999);
}

#[test]
fn errors_and_login_defaults_match_the_native_api() {
    use ErrorCode::*;
    assert_eq!(Error::default().code, Unknown as u32);
    assert_eq!(InvalidToken as u32, 102302);
    assert_eq!(InvalidParameter as u32, 191004);
    let option = LoginOption::default();
    assert_eq!(option.auth_type, LoginAuthType::Default);
    assert_eq!(option.retry_count, 3);
    assert_eq!(option.timeout, u64::from(DEFAULT_LOGIN_TIMEOUT));
    assert_eq!(DataSyncDetail::default().state, DataSyncState::Waiting);
}

#[test]
fn message_types_preserve_sdk_acronyms_and_values() {
    assert_eq!(P2PMessageReadReceipt::default().timestamp, 0);
    assert_eq!(ConversationType::from(1), ConversationType::P2P);
    assert_eq!(SearchStrategy::from(0), SearchStrategy::SQLLike);
    assert_eq!(SearchStrategy::from(1), SearchStrategy::FTS);
    assert_eq!(
        MessageSearchExParams::default().strategy,
        SearchStrategy::FTS
    );
    assert_eq!(MessageAIRegenOpType::from(1), MessageAIRegenOpType::Update);
}
