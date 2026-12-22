use crate::message_service::LISTENERS;
use crate::*;
use listener::dispatch;

pub(crate) fn message_listener(user_data: *mut c_void) -> sys::MessageListener {
    sys::MessageListener {
        has_listener: Some(has_listener),
        on_receive_messages: Some(on_receive_messages),
        on_receive_p2p_message_read_receipts: Some(on_receive_p2p_message_read_receipts),
        on_receive_team_message_read_receipts: Some(on_receive_team_message_read_receipts),
        on_message_revoke_notifications: Some(on_message_revoke_notifications),
        on_message_pin_notification: Some(on_message_pin_notification),
        on_message_quick_comment_notification: Some(on_message_quick_comment_notification),
        on_message_deleted_notifications: Some(on_message_deleted_notifications),
        on_clear_history_notifications: Some(on_clear_history_notifications),
        on_send_message: Some(on_send_message),
        on_receive_messages_modified: Some(on_receive_messages_modified),
        release: Some(listener::release_registration_id),
        user_data,
    }
}

unsafe extern "C" fn has_listener(event: i32, user_data: *mut c_void) -> u8 {
    let registration_id = *user_data.cast::<u64>();
    use sys::message_event::*;
    listener::interested(&LISTENERS, registration_id, |l| match event {
        RECEIVE_MESSAGES => l.on_receive_messages.is_some(),
        RECEIVE_P2P_MESSAGE_READ_RECEIPTS => l.on_receive_p2p_message_read_receipts.is_some(),
        RECEIVE_TEAM_MESSAGE_READ_RECEIPTS => l.on_receive_team_message_read_receipts.is_some(),
        MESSAGE_REVOKE_NOTIFICATIONS => l.on_message_revoke_notifications.is_some(),
        MESSAGE_PIN_NOTIFICATION => l.on_message_pin_notification.is_some(),
        MESSAGE_QUICK_COMMENT_NOTIFICATION => l.on_message_quick_comment_notification.is_some(),
        MESSAGE_DELETED_NOTIFICATIONS => l.on_message_deleted_notifications.is_some(),
        CLEAR_HISTORY_NOTIFICATIONS => l.on_clear_history_notifications.is_some(),
        SEND_MESSAGE => l.on_send_message.is_some(),
        RECEIVE_MESSAGES_MODIFIED => l.on_receive_messages_modified.is_some(),
        _ => false,
    }) as u8
}

unsafe extern "C" fn on_receive_messages(messages: sys::MessageList, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    let messages: Vec<Message> = slice(messages.data, messages.len)
        .iter()
        .map(|v| Message::from_raw(v))
        .collect();
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_receive_messages {
            f(&messages);
        }
    });
}
unsafe extern "C" fn on_receive_p2p_message_read_receipts(
    read_receipts: sys::P2PMessageReadReceiptList,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let read_receipts: Vec<P2PMessageReadReceipt> = slice(read_receipts.data, read_receipts.len)
        .iter()
        .map(|v| P2PMessageReadReceipt::from_raw(v))
        .collect();
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_receive_p2p_message_read_receipts {
            f(&read_receipts);
        }
    });
}
unsafe extern "C" fn on_receive_team_message_read_receipts(
    read_receipts: sys::TeamMessageReadReceiptList,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let read_receipts: Vec<TeamMessageReadReceipt> = slice(read_receipts.data, read_receipts.len)
        .iter()
        .map(|v| TeamMessageReadReceipt::from_raw(v))
        .collect();
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_receive_team_message_read_receipts {
            f(&read_receipts);
        }
    });
}
unsafe extern "C" fn on_message_revoke_notifications(
    revoke_notifications: sys::MessageRevokeNotificationList,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let revoke_notifications: Vec<MessageRevokeNotification> =
        slice(revoke_notifications.data, revoke_notifications.len)
            .iter()
            .map(|v| MessageRevokeNotification::from_raw(v))
            .collect();
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_message_revoke_notifications {
            f(&revoke_notifications);
        }
    });
}
unsafe extern "C" fn on_message_pin_notification(
    pin_notification: sys::MessagePinNotification,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let pin_notification: MessagePinNotification =
        MessagePinNotification::from_raw(&pin_notification);
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_message_pin_notification {
            f(&pin_notification);
        }
    });
}
unsafe extern "C" fn on_message_quick_comment_notification(
    quick_comment_notification: sys::MessageQuickCommentNotification,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let quick_comment_notification: MessageQuickCommentNotification =
        MessageQuickCommentNotification::from_raw(&quick_comment_notification);
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_message_quick_comment_notification {
            f(&quick_comment_notification);
        }
    });
}
unsafe extern "C" fn on_message_deleted_notifications(
    message_deleted_notification: sys::MessageDeletedNotificationList,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let message_deleted_notification: Vec<MessageDeletedNotification> = slice(
        message_deleted_notification.data,
        message_deleted_notification.len,
    )
    .iter()
    .map(|v| MessageDeletedNotification::from_raw(v))
    .collect();
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_message_deleted_notifications {
            f(&message_deleted_notification);
        }
    });
}
unsafe extern "C" fn on_clear_history_notifications(
    clear_history_notification: sys::ClearHistoryNotificationList,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let clear_history_notification: Vec<ClearHistoryNotification> = slice(
        clear_history_notification.data,
        clear_history_notification.len,
    )
    .iter()
    .map(|v| ClearHistoryNotification::from_raw(v))
    .collect();
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_clear_history_notifications {
            f(&clear_history_notification);
        }
    });
}
unsafe extern "C" fn on_send_message(message: sys::Message, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    let message: Message = Message::from_raw(&message);
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_send_message {
            f(&message);
        }
    });
}
unsafe extern "C" fn on_receive_messages_modified(
    messages: sys::MessageList,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let messages: Vec<Message> = slice(messages.data, messages.len)
        .iter()
        .map(|v| Message::from_raw(v))
        .collect();
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_receive_messages_modified {
            f(&messages);
        }
    });
}
pub(crate) unsafe extern "C" fn receive_modify_message_result(
    value: *const sys::ModifyMessageResult,
    user_data: *mut c_void,
) {
    request::result(user_data, value.as_ref(), |value| -> ModifyMessageResult {
        ModifyMessageResult::from_raw(value)
    });
}
pub(crate) unsafe extern "C" fn receive_message_list(
    value: *const sys::MessageList,
    user_data: *mut c_void,
) {
    request::result(user_data, value.as_ref(), |value| -> Vec<Message> {
        slice(value.data, value.len)
            .iter()
            .map(|v| Message::from_raw(v))
            .collect()
    });
}
pub(crate) unsafe extern "C" fn receive_message_list_result(
    value: *const sys::MessageListResult,
    user_data: *mut c_void,
) {
    request::result(user_data, value.as_ref(), |value| -> MessageListResult {
        MessageListResult::from_raw(value)
    });
}
pub(crate) unsafe extern "C" fn receive_thread_message_list_result(
    value: *const sys::ThreadMessageListResult,
    user_data: *mut c_void,
) {
    request::result(
        user_data,
        value.as_ref(),
        |value| -> ThreadMessageListResult { ThreadMessageListResult::from_raw(value) },
    );
}
pub(crate) unsafe extern "C" fn receive_message(
    value: *const sys::Message,
    user_data: *mut c_void,
) {
    request::result(user_data, value.as_ref(), |value| -> Message {
        Message::from_raw(value)
    });
}
pub(crate) unsafe extern "C" fn receive_text_translation_result(
    value: *const sys::TextTranslationResult,
    user_data: *mut c_void,
) {
    request::result(
        user_data,
        value.as_ref(),
        |value| -> TextTranslationResult { TextTranslationResult::from_raw(value) },
    );
}
pub(crate) unsafe extern "C" fn receive_message_pin_list(
    value: *const sys::MessagePinList,
    user_data: *mut c_void,
) {
    request::result(user_data, value.as_ref(), |value| -> Vec<MessagePin> {
        slice(value.data, value.len)
            .iter()
            .map(|v| MessagePin::from_raw(v))
            .collect()
    });
}
pub(crate) unsafe extern "C" fn receive_string_message_quick_comment_list_map(
    value: *const sys::StringMessageQuickCommentListMap,
    user_data: *mut c_void,
) {
    request::result(
        user_data,
        value.as_ref(),
        |value| -> BTreeMap<String, Vec<MessageQuickComment>> {
            slice(value.data, value.len)
                .iter()
                .map(|v| {
                    (
                        text(v.key),
                        slice(v.value.data, v.value.len)
                            .iter()
                            .map(|v| MessageQuickComment::from_raw(v))
                            .collect(),
                    )
                })
                .collect()
        },
    );
}
pub(crate) unsafe extern "C" fn receive_collection(
    value: *const sys::Collection,
    user_data: *mut c_void,
) {
    request::result(user_data, value.as_ref(), |value| -> Collection {
        Collection::from_raw(value)
    });
}
pub(crate) unsafe extern "C" fn receive_collection_list(
    value: *const sys::CollectionList,
    user_data: *mut c_void,
) {
    request::result(user_data, value.as_ref(), |value| -> Vec<Collection> {
        slice(value.data, value.len)
            .iter()
            .map(|v| Collection::from_raw(v))
            .collect()
    });
}
pub(crate) unsafe extern "C" fn receive_collection_list_result(
    value: *const sys::CollectionListResult,
    user_data: *mut c_void,
) {
    request::result(user_data, value.as_ref(), |value| -> CollectionListResult {
        CollectionListResult::from_raw(value)
    });
}
pub(crate) unsafe extern "C" fn receive_p2p_message_read_receipt(
    value: *const sys::P2PMessageReadReceipt,
    user_data: *mut c_void,
) {
    request::result(
        user_data,
        value.as_ref(),
        |value| -> P2PMessageReadReceipt { P2PMessageReadReceipt::from_raw(value) },
    );
}
pub(crate) unsafe extern "C" fn receive_team_message_read_receipt_list(
    value: *const sys::TeamMessageReadReceiptList,
    user_data: *mut c_void,
) {
    request::result(
        user_data,
        value.as_ref(),
        |value| -> Vec<TeamMessageReadReceipt> {
            slice(value.data, value.len)
                .iter()
                .map(|v| TeamMessageReadReceipt::from_raw(v))
                .collect()
        },
    );
}
pub(crate) unsafe extern "C" fn receive_team_message_read_receipt_detail(
    value: *const sys::TeamMessageReadReceiptDetail,
    user_data: *mut c_void,
) {
    request::result(
        user_data,
        value.as_ref(),
        |value| -> TeamMessageReadReceiptDetail { TeamMessageReadReceiptDetail::from_raw(value) },
    );
}
pub(crate) unsafe extern "C" fn receive_message_search_result(
    value: *const sys::MessageSearchResult,
    user_data: *mut c_void,
) {
    request::result(user_data, value.as_ref(), |value| -> MessageSearchResult {
        MessageSearchResult::from_raw(value)
    });
}

#[test]
fn only_convert_subscribed_message_events_in_the_active_registration_id() {
    use sys::message_event::{RECEIVE_MESSAGES, SEND_MESSAGE};
    let registration_id = listener::next_id();
    let wants = |registration_id: u64, event| unsafe {
        has_listener(
            event,
            std::ptr::from_ref(&registration_id).cast_mut().cast(),
        )
    };
    assert_eq!(wants(registration_id, RECEIVE_MESSAGES), 0);
    let subscribe = || {
        listener::subscribe(
            &LISTENERS,
            registration_id,
            MessageListener {
                on_receive_messages: Some(Box::new(|_| {})),
                ..Default::default()
            },
        )
    };
    let first = subscribe();
    assert_eq!(wants(registration_id, RECEIVE_MESSAGES), 1);
    assert_eq!(wants(registration_id, SEND_MESSAGE), 0);
    assert_eq!(wants(registration_id, -1), 0);
    assert_eq!(wants(listener::next_id(), RECEIVE_MESSAGES), 0);
    let second = subscribe();
    first.unsubscribe();
    assert_eq!(wants(registration_id, RECEIVE_MESSAGES), 1);
    drop(second);
    assert_eq!(wants(registration_id, RECEIVE_MESSAGES), 0);
}
