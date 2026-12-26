use crate::*;

#[test]
fn call_message_round_trip_preserves_nested_fields_after_inputs_drop() {
    let restored = {
        let call = MessageCallAttachment {
            raw: "call-record".into(),
            channel_id: "room".into(),
            durations: vec![
                MessageCallDuration {
                    account_id: "alice".into(),
                    duration: 30,
                },
                MessageCallDuration {
                    account_id: "bob".into(),
                    duration: u32::MAX,
                },
            ],
            ..Default::default()
        };
        let message = Message {
            message_type: MessageType::Call,
            attachment: Some(call.into()),
            server_extension: Some(String::new()),
            local_extension: None,
            callback_extension: Some("callback".into()),
            modify_time: Some(u64::MAX),
            ..Default::default()
        };
        let inputs = Inputs::default();
        let raw = message.to_raw(&inputs);
        // The message and its attachment use different native type codes.
        assert_eq!(raw.message_type, 12);
        let attachment = unsafe { raw.attachment.as_ref() }.unwrap();
        assert_eq!(attachment.attachment_type, 7);
        assert!(!raw.server_extension.data.is_null());
        assert_eq!(raw.server_extension.len, 0);
        assert!(raw.local_extension.data.is_null());
        // Both the backing strings and the nested views are still alive.
        unsafe { Message::from_raw(&raw) }
    };
    assert_eq!(restored.message_type, MessageType::Call);
    assert_eq!(restored.modify_time, Some(u64::MAX));
    assert_eq!(restored.server_extension.as_deref(), Some(""));
    assert_eq!(restored.local_extension, None);
    assert_eq!(restored.callback_extension.as_deref(), Some("callback"));
    let attachment = restored.attachment.unwrap();
    assert_eq!(attachment.raw(), "call-record");
    let MessageAttachment::Call(call) = attachment else {
        panic!("expected a call attachment");
    };
    assert_eq!(call.channel_id, "room");
    assert_eq!(call.durations.len(), 2);
    assert_eq!(call.durations[0].account_id, "alice");
    assert_eq!(call.durations[0].duration, 30);
    assert_eq!(call.durations[1].account_id, "bob");
    assert_eq!(call.durations[1].duration, u32::MAX);
}

#[test]
fn missing_attachment_details_preserve_the_raw_type_and_payload() {
    for code in [i32::from(MessageAttachmentType::Image), 9876] {
        let raw = sys::MessageAttachment {
            raw: "payload".into(),
            attachment_type: code,
            detail: std::ptr::null(),
        };
        let attachment = unsafe { MessageAttachment::from_raw(&raw) };
        assert_eq!(attachment.raw(), "payload");
        assert!(matches!(attachment, MessageAttachment::Unknown { kind, .. } if kind == code));
        let view = attachment.to_raw(&Inputs::default());
        assert_eq!(view.attachment_type, code);
        assert!(view.detail.is_null());
    }
}

#[test]
fn typed_attachments_preserve_kind_and_raw_payload() {
    macro_rules! check {
        ($kind:ident, $ty:ident) => {{
            let item: MessageAttachment = $ty {
                raw: "payload".into(),
                ..Default::default()
            }
            .into();
            let inputs = Inputs::default();
            let view = item.to_raw(&inputs);
            assert_eq!(
                view.attachment_type,
                i32::from(MessageAttachmentType::$kind)
            );
            assert!(!view.detail.is_null());
            let restored = unsafe { MessageAttachment::from_raw(&view) };
            assert!(matches!(restored, MessageAttachment::$kind(_)));
            assert_eq!(restored.raw(), "payload");
        }};
    }
    check!(File, MessageFileAttachment);
    check!(Image, MessageImageAttachment);
    check!(Audio, MessageAudioAttachment);
    check!(Video, MessageVideoAttachment);
    check!(Location, MessageLocationAttachment);
    check!(Call, MessageCallAttachment);
    check!(TeamNotification, MessageTeamNotificationAttachment);
    check!(ChatroomNotification, ChatroomNotificationAttachment);
    check!(
        ChatroomMessageRevokeNotification,
        ChatroomMessageRevokeNotificationAttachment
    );
    check!(
        ChatroomQueueNotification,
        ChatroomQueueNotificationAttachment
    );
    check!(
        ChatroomChatBannedNotification,
        ChatroomChatBannedNotificationAttachment
    );
    check!(
        ChatroomMemberEnterNotification,
        ChatroomMemberEnterNotificationAttachment
    );
    check!(
        ChatroomMemberRoleUpdateNotification,
        ChatroomMemberRoleUpdateAttachment
    );
}

#[test]
fn file_attachments_expose_shared_properties() {
    let image = MessageImageAttachment {
        url: "https://example.com/photo.jpg".into(),
        path: "photo.jpg".into(),
        size: 300,
        ..Default::default()
    };
    let file: &dyn FileAttachment = &image;
    assert_eq!(file.url(), image.url);
    assert_eq!(file.path(), image.path);
    assert_eq!(file.size(), image.size);
    for file in [
        &MessageAudioAttachment::default() as &dyn FileAttachment,
        &MessageFileAttachment::default(),
        &MessageVideoAttachment::default(),
    ] {
        assert!(file.url().is_empty());
        assert!(file.path().is_empty());
        assert_eq!(file.size(), 0);
    }
}

#[test]
fn plain_and_custom_attachments_pass_their_payload_without_details() {
    struct Sticker;
    impl CustomAttachment for Sticker {
        fn into_raw(self) -> String {
            "sticker".into()
        }
    }
    let empty = MessageAttachment::default();
    assert!(matches!(empty, MessageAttachment::Universal(ref raw) if raw.is_empty()));
    let custom = MessageAttachment::custom(Sticker);
    assert!(matches!(custom, MessageAttachment::Custom(ref raw) if raw == "sticker"));
    for item in [empty, custom] {
        let view = item.to_raw(&Inputs::default());
        assert!(view.detail.is_null());
        let restored = unsafe { MessageAttachment::from_raw(&view) };
        assert_eq!(
            std::mem::discriminant(&restored),
            std::mem::discriminant(&item)
        );
        assert_eq!(restored.raw(), item.raw());
    }
}

#[test]
fn media_headers_are_copied_by_key_including_empty_values() {
    let result = {
        let pairs = [
            sys::StringPair {
                key: "X-Zone".into(),
                value: "west".into(),
            },
            sys::StringPair {
                key: "X-Label".into(),
                value: "".into(),
            },
        ];
        let raw = sys::GetMediaResourceInfoResult {
            url: "https://example.com/image".into(),
            auth_headers: sys::StringMap {
                data: pairs.as_ptr(),
                len: pairs.len(),
            },
        };
        unsafe { GetMediaResourceInfoResult::from_raw(&raw) }
    };
    assert_eq!(result.url, "https://example.com/image");
    assert_eq!(result.auth_headers.len(), 2);
    assert_eq!(result.auth_headers["X-Zone"], "west");
    assert_eq!(result.auth_headers["X-Label"], "");
}

#[test]
fn join_action_params_borrow_optional_utf8_fields_independently() {
    for (postscript, extension) in [
        (None, None),
        (Some(""), None),
        (None, Some("")),
        (Some("申请入群"), Some("source=扫码")),
    ] {
        let params = TeamJoinActionParams {
            postscript: postscript.map(str::to_owned),
            server_extension: extension.map(str::to_owned),
        };
        let raw = params.to_raw();
        for (view, expected) in [
            (raw.postscript, params.postscript.as_deref()),
            (raw.server_extension, params.server_extension.as_deref()),
        ] {
            assert_eq!(view.data, expected.map_or(std::ptr::null(), str::as_ptr));
            assert_eq!(view.len, expected.map_or(0, str::len));
        }
    }
}
