use futures_executor::block_on;
use futures_util::{FutureExt, StreamExt};
use nim::*;
use std::{env, fs, process};

fn check_listeners() -> impl FnOnce() {
    macro_rules! listeners {
        ($($get:ident,)+) => {{
            $(
                let $get = Client::$get().unwrap();
                let watch = $get.subscribe().unwrap();
                drop(watch);
                drop($get.subscribe().unwrap());
            )+
            move || {
                $(
                    let error = $get.subscribe().unwrap_err();
                    assert_eq!(error.code, ErrorCode::Misuse as u32, stringify!($get));
                )+
            }
        }};
    }

    listeners! {
        conversation_service,
        local_conversation_service,
        conversation_group_service,
        notification_service,
        team_service,
        setting_service,
        user_service,
        friend_service,
        ai_service,
        signalling_service,
        subscription_service,
        passthrough_service,
        statistics_service,
        topic_service,
    }
}

fn check_offline_requests() -> Result<()> {
    let conversations = Client::conversation_service()?;
    let local = Client::local_conversation_service()?;
    assert_eq!(conversations.get_total_unread_count()?, 0);
    assert_eq!(local.get_total_unread_count()?, 0);

    let users = Client::user_service()?;
    let friends = Client::friend_service()?;
    let messages = Client::message_service()?;
    let image = Message {
        message_type: MessageType::Image,
        conversation_id: "alice|1|bob".into(),
        ..Default::default()
    };
    assert!(!messages.is_peer_read(&image)?);
    let page = MessageListOption {
        conversation_id: image.conversation_id.clone(),
        anchor_message: Some(image.clone()),
        ..Default::default()
    };
    // Without login these calls must reach the SDK's conversation check.
    for error in [
        block_on(messages.get_message_list_ex(&page)).unwrap_err(),
        block_on(messages.cancel_message_attachment_upload(&image)).unwrap_err(),
    ] {
        assert_eq!(error.code, ErrorCode::IllegalState as u32);
    }

    check_filter_lifetime(&messages)?;

    check_team_join_requests()?;

    let ai = Client::ai_service()?;
    let params = ProxyAIModelCallParams::default();
    // The SDK rejects these empty inputs before any database or network access.
    for error in [
        block_on(users.get_user_list(&[])).unwrap_err(),
        block_on(friends.get_friend_by_ids(&[])).unwrap_err(),
        block_on(messages.get_message_list_by_ids(&[])).unwrap_err(),
        block_on(ai.proxy_ai_model_call(&params)).unwrap_err(),
        block_on(ai.proxy_ai_model_stream_call(&params)).unwrap_err(),
    ] {
        assert_eq!(error.code, ErrorCode::InvalidParameter as u32);
    }
    Ok(())
}

fn check_team_join_requests() -> Result<()> {
    // Both API generations reject an empty team ID before accessing the network.
    let teams = Client::team_service()?;
    let info = TeamJoinActionInfo::default();
    let params = TeamJoinActionParams {
        postscript: Some("申请入群".into()),
        server_extension: Some("source=qr".into()),
    };
    for error in [
        block_on(teams.apply_join_team("", TeamType::Normal, "")).unwrap_err(),
        block_on(teams.accept_invitation(&info)).unwrap_err(),
        block_on(teams.reject_invitation(&info, "")).unwrap_err(),
        block_on(teams.accept_join_application(&info)).unwrap_err(),
        block_on(teams.reject_join_application(&info, "")).unwrap_err(),
        block_on(teams.apply_join_team_ex("", TeamType::Normal, &params)).unwrap_err(),
        block_on(teams.accept_invitation_ex(&info, &params)).unwrap_err(),
        block_on(teams.reject_invitation_ex(&info, &params)).unwrap_err(),
        block_on(teams.accept_join_application_ex(&info, &params)).unwrap_err(),
        block_on(teams.reject_join_application_ex(&info, &params)).unwrap_err(),
    ] {
        assert_eq!(error.code, ErrorCode::InvalidParameter as u32);
    }
    Ok(())
}

fn check_filter_lifetime(messages: &MessageService) -> Result<()> {
    let marker = std::sync::Arc::new(());
    let weak = std::sync::Arc::downgrade(&marker);
    messages.set_message_filter(Some(Box::new(move |_| {
        let _keep = &marker;
        false
    })))?;
    assert!(weak.upgrade().is_some());
    let replacement = std::sync::Arc::new(());
    let current = std::sync::Arc::downgrade(&replacement);
    messages.set_message_filter(Some(Box::new(move |_| {
        let _keep = &replacement;
        true
    })))?;
    assert!(weak.upgrade().is_none());
    assert!(current.upgrade().is_some());
    messages.set_message_filter(None)?;
    assert!(current.upgrade().is_none());
    Ok(())
}

#[test]
fn im_services_are_stateless_and_rooms_only_store_the_sdk_id() {
    use std::mem::size_of;
    assert_eq!(size_of::<LoginService>(), 0);
    assert_eq!(size_of::<MessageService>(), 0);
    assert_eq!(size_of::<ChatroomClient>(), size_of::<u32>());
    assert_eq!(size_of::<ChatroomService>(), size_of::<u32>());
    assert_eq!(size_of::<ChatroomQueueService>(), size_of::<u32>());
}

#[test]
#[ignore = "requires the native NIM SDK on the library search path"]
fn offline_services_check_initialization_and_release_listeners() -> Result<()> {
    let dir = env::temp_dir().join(format!("nim-services-test-{}", process::id()));
    fs::create_dir(&dir).unwrap();
    let option = InitOption {
        app_key: "offline-test".into(),
        app_data_path: dir.to_str().unwrap().into(),
        basic_option: BasicOption {
            enable_cloud_conversation: true,
            enable_compass: false,
            sdk_log_level: SdkLogLevel::Fatal,
            ..Default::default()
        },
        ..Default::default()
    };
    Client::init(option.clone())?;
    let check_uninitialized_listeners = check_listeners();
    check_offline_requests()?;
    let messages = Client::message_service()?;
    let watch = || messages.subscribe();
    let mut active = watch()?;
    drop(watch()?);
    assert!(active.next().now_or_never().is_none());

    let parser = std::sync::Arc::new(());
    let register = |service: MessageService| {
        let captured = parser.clone();
        service.register_custom_attachment_parser(Box::new(move |_, _| {
            let _keep = &captured;
            None
        }))
    };
    let previous = register(messages)?;
    register(messages)?.unregister();
    drop(register(messages)?);
    assert_eq!(std::sync::Arc::strong_count(&parser), 2);

    // A URL without the short-link flag is returned locally, without a request.
    let storage = Client::storage_service()?;
    let url = "https://files.example.com/photo.jpg";
    assert_eq!(block_on(storage.short_url_to_long(url))?, url);
    storage.get_storage_scene_list()?;
    for attachment in [
        MessageAttachment::Location(Default::default()),
        MessageAttachment::Unknown {
            kind: i32::from(MessageAttachmentType::Image),
            raw: String::new(),
        },
    ] {
        let invalid = DownloadMessageAttachmentParams {
            attachment: Some(attachment),
            ..Default::default()
        };
        let error = block_on(storage.download_attachment(&invalid, None)).unwrap_err();
        assert_eq!(error.code, ErrorCode::InvalidParameter as u32);
    }
    let config = Client::setting_service()?.get_dnd_config();
    Client::uninit()?;
    let error = config.unwrap_err();
    assert_eq!(error.code, ErrorCode::IllegalState as u32);
    assert_eq!(error.desc, "user database is unavailable");

    check_uninitialized_listeners();
    assert_eq!(std::sync::Arc::strong_count(&parser), 1);
    assert!(matches!(active.next().now_or_never(), Some(None)));
    assert_eq!(watch().unwrap_err().code, ErrorCode::Misuse as u32);
    assert!(matches!(
        storage.get_storage_scene_list(),
        Err(Error { code: 191001, .. })
    ));
    assert_eq!(
        block_on(storage.short_url_to_long(url)).unwrap_err().code,
        191001
    );
    Client::init(option)?;
    assert_eq!(block_on(storage.short_url_to_long(url))?, url);
    let mut current = watch()?;
    drop(active);
    assert!(current.next().now_or_never().is_none());
    drop(current);
    let current_parser = register(messages)?;
    drop(previous);
    assert_eq!(std::sync::Arc::strong_count(&parser), 2);
    current_parser.unregister();
    assert_eq!(std::sync::Arc::strong_count(&parser), 1);
    Client::uninit()?;
    fs::remove_dir_all(dir).unwrap();
    Ok(())
}
