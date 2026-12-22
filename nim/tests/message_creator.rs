use nim::*;
use std::{env, fs, process};

macro_rules! check_creators {
    ($ty:ident, $path:expr) => {{
        let text = $ty::text("hello")?;
        assert_eq!(text.message_type, MessageType::Text);
        assert_eq!(text.text, "hello");
        assert!(!text.message_client_id.is_empty());
        assert!(text.create_time > 0);

        let custom = $ty::custom_with_attachment("payload", 42)?;
        assert_eq!(custom.message_type, MessageType::Custom);
        assert_eq!(custom.sub_type, 42);
        assert!(matches!(custom.attachment, Some(MessageAttachment::Custom(raw)) if raw == "payload"));
        assert_eq!($ty::custom_with_attachment("payload", -1)?.sub_type, 0);
        let location = $ty::location(30.25, 120.15, "West Lake")?;
        assert!(matches!(location.attachment, Some(MessageAttachment::Location(a))
            if (a.latitude, a.longitude) == (30.25, 120.15) && a.address == "West Lake" && !a.raw.is_empty()));
        let audio = $ty::audio($path, "", "", 1200)?;
        assert!(matches!(audio.attachment, Some(MessageAttachment::Audio(a)) if a.duration == 1200));
        let video = $ty::video($path, "", "", 3000, 640, 480)?;
        assert!(matches!(video.attachment, Some(MessageAttachment::Video(a))
            if (a.duration, a.width, a.height) == (3000, 640, 480)));
        let image = $ty::image($path, "pic", "scene", 320, 240)?;
        assert!(matches!(image.attachment, Some(MessageAttachment::Image(a))
            if (a.width, a.height) == (320, 240) && a.name == "pic" && a.scene_name == "scene"));

        let file = $ty::file($path, "", "")?;
        let Some(MessageAttachment::File(attachment)) = &file.attachment else {
            panic!("missing file attachment");
        };
        assert_eq!(attachment.size, 3);
        assert_eq!(attachment.name, "sample.txt");
        assert_eq!(attachment.scene_name, "nim_default_im");
        assert!(!attachment.md5.is_empty());
        assert!(!attachment.raw.is_empty());
        let invalid = ErrorCode::InvalidParameter as u32;
        assert_eq!($ty::forward(&file).unwrap_err().code, invalid);
        assert_eq!($ty::forward(&$ty::tips("tip")?).unwrap_err().code, invalid);
        for message_type in [MessageType::Image, MessageType::Audio, MessageType::Video, MessageType::File] {
            for attachment in [None, Some(MessageAttachment::Custom("wrong".into()))] {
                let bad = $ty { message_type, attachment, ..Default::default() };
                assert_eq!($ty::forward(&bad).unwrap_err().code, invalid);
            }
        }

        let url = "https://files.example.com/sample.txt";
        let uploaded = MessageFileAttachment {
            url: url.into(),
            ..attachment.as_ref().clone()
        };
        let source = $ty {
            attachment: Some(uploaded.into()),
            ..file
        };
        let forwarded = $ty::forward(&source)?;
        assert_ne!(source.message_client_id, forwarded.message_client_id);
        assert!(matches!(forwarded.attachment, Some(MessageAttachment::File(a)) if a.url == url && a.path.is_empty()));
        assert!(matches!(source.attachment, Some(MessageAttachment::File(a)) if a.path == $path));
    }};
}

fn check_call() -> Result<()> {
    let member = MessageCallDuration {
        account_id: "alice".into(),
        duration: 42,
    };
    let call = Message::call(1, "channel", 2, &[member], "finished")?;
    assert_eq!(call.message_type, MessageType::Call);
    assert_eq!(call.text, "finished");
    let Some(MessageAttachment::Call(attachment)) = call.attachment else {
        panic!("missing call attachment");
    };
    assert_eq!(attachment.channel_id, "channel");
    assert_eq!(attachment.durations[0].account_id, "alice");
    assert_eq!(attachment.durations[0].duration, 42);
    assert!(!attachment.raw.is_empty());
    Ok(())
}

#[test]
#[ignore = "requires the native NIM and chatroom SDKs on the library search path"]
fn creators_use_their_own_sdk_without_login_or_a_room_instance() -> Result<()> {
    let dir = env::temp_dir().join(format!("nim-creator-test-{}", process::id()));
    fs::create_dir(&dir).unwrap();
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
    let file = dir.join("sample.txt");
    fs::write(&file, b"abc").unwrap();
    let path = file.to_str().unwrap();
    let misuse = ErrorCode::Misuse as u32;
    assert_eq!(Message::text("hello").unwrap_err().code, misuse);
    Client::init(option.clone())?;
    assert_eq!(ChatroomMessage::text("hello").unwrap_err().code, misuse);
    check_creators!(Message, path);
    let custom = Message::custom("caption", "payload")?;
    assert_eq!(custom.text, "caption");
    assert!(
        matches!(custom.attachment, Some(MessageAttachment::Universal(raw)) if raw == "payload")
    );
    check_call()?;
    Client::uninit()?;

    ChatroomClient::init(option)?;
    assert_eq!(Message::text("hello").unwrap_err().code, misuse);
    check_creators!(ChatroomMessage, path);
    let custom = ChatroomMessage::custom("payload")?;
    assert!(
        matches!(custom.attachment, Some(MessageAttachment::Universal(raw)) if raw == "payload")
    );
    ChatroomClient::uninit()?;
    assert_eq!(ChatroomMessage::text("hello").unwrap_err().code, misuse);
    fs::remove_dir_all(dir).unwrap();
    Ok(())
}
