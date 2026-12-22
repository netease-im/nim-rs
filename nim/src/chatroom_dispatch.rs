use crate::native_callback::{attach, dispatch, release, Handle};
use crate::*;

// The native handle owns a copy of the callbacks even after instance destruction.
// Detach subscriptions under the lifecycle lock, then release them outside it.
static LISTENERS: Mutex<BTreeMap<(u32, u64), Subscription>> = Mutex::new(BTreeMap::new());

pub(crate) fn detach(instance: Option<u32>) -> Vec<Subscription> {
    LISTENERS
        .lock()
        .unwrap()
        .extract_if(.., |(id, _), _| instance.is_none_or(|target| target == *id))
        .map(|(_, subscription)| subscription)
        .collect()
}

// The native functions must all operate on the same handle and context type.
pub(crate) unsafe fn register<T: Send + Sync + 'static, H: 'static>(
    id: u32,
    value: T,
    add: impl FnOnce(u32, *mut c_void, *mut *mut H) -> sys::Error,
    remove: unsafe extern "C" fn(u32, *const H) -> sys::Error,
    release: unsafe extern "C" fn(*mut H),
) -> Result<impl FnOnce() + Send + 'static> {
    chatroom_client::with_instance(id, || {
        let cleanup = attach(value, move |context| {
            let mut raw = std::ptr::null_mut();
            check(add(id, context, &mut raw))?;
            let handle = Handle::new(raw, release)?;
            Ok(move || {
                let _ = chatroom_client::with_instance(id, || check(remove(id, handle.as_ptr())));
                drop(handle);
            })
        })?;
        let key = (id, listener::next_id());
        LISTENERS
            .lock()
            .unwrap()
            .insert(key, Subscription::new(cleanup));
        Ok(move || {
            let subscription = LISTENERS.lock().unwrap().remove(&key);
            drop(subscription);
        })
    })
}

// The SDK's listener copies keep the context alive through the last in-flight callback.
unsafe extern "C" fn drop_listener(context: *mut c_void) {
    release::<ChatroomListener>(context);
}

pub(crate) fn chatroom_listener(user_data: *mut c_void) -> sys::ChatroomListener {
    sys::ChatroomListener {
        has_listener: Some(has_listener),
        on_receive_messages: Some(on_receive_messages),
        on_chatroom_member_enter: Some(on_chatroom_member_enter),
        on_chatroom_member_exit: Some(on_chatroom_member_exit),
        on_chatroom_member_role_updated: Some(on_chatroom_member_role_updated),
        on_chatroom_member_info_updated: Some(on_chatroom_member_info_updated),
        on_self_chat_banned_updated: Some(on_self_chat_banned_updated),
        on_self_temp_chat_banned_updated: Some(on_self_temp_chat_banned_updated),
        on_chatroom_info_updated: Some(on_chatroom_info_updated),
        on_chatroom_chat_banned_updated: Some(on_chatroom_chat_banned_updated),
        on_message_revoked_notification: Some(on_message_revoked_notification),
        on_chatroom_tags_updated: Some(on_chatroom_tags_updated),
        on_send_message: Some(on_send_message),
        release: Some(drop_listener),
        user_data,
    }
}

unsafe extern "C" fn has_listener(event: i32, context: *mut c_void) -> u8 {
    use sys::chatroom_event::*;
    native_callback::interested(context, |l: &ChatroomListener| match event {
        RECEIVE_MESSAGES => l.on_receive_messages.is_some(),
        CHATROOM_MEMBER_ENTER => l.on_chatroom_member_enter.is_some(),
        CHATROOM_MEMBER_EXIT => l.on_chatroom_member_exit.is_some(),
        CHATROOM_MEMBER_ROLE_UPDATED => l.on_chatroom_member_role_updated.is_some(),
        CHATROOM_MEMBER_INFO_UPDATED => l.on_chatroom_member_info_updated.is_some(),
        SELF_CHAT_BANNED_UPDATED => l.on_self_chat_banned_updated.is_some(),
        SELF_TEMP_CHAT_BANNED_UPDATED => l.on_self_temp_chat_banned_updated.is_some(),
        CHATROOM_INFO_UPDATED => l.on_chatroom_info_updated.is_some(),
        CHATROOM_CHAT_BANNED_UPDATED => l.on_chatroom_chat_banned_updated.is_some(),
        MESSAGE_REVOKED_NOTIFICATION => l.on_message_revoked_notification.is_some(),
        CHATROOM_TAGS_UPDATED => l.on_chatroom_tags_updated.is_some(),
        SEND_MESSAGE => l.on_send_message.is_some(),
        _ => false,
    }) as u8
}

unsafe extern "C" fn on_receive_messages(messages: sys::ChatroomMessageList, context: *mut c_void) {
    dispatch(context, |listener: &ChatroomListener| {
        if let Some(handler) = &listener.on_receive_messages {
            let messages: Vec<ChatroomMessage> = slice(messages.data, messages.len)
                .iter()
                .map(|v| ChatroomMessage::from_raw(v))
                .collect();
            handler(&messages);
        }
    });
}

unsafe extern "C" fn on_chatroom_member_enter(member: sys::ChatroomMember, context: *mut c_void) {
    dispatch(context, |listener: &ChatroomListener| {
        if let Some(handler) = &listener.on_chatroom_member_enter {
            handler(&ChatroomMember::from_raw(&member));
        }
    });
}

unsafe extern "C" fn on_chatroom_member_exit(account_id: sys::StringView, context: *mut c_void) {
    dispatch(context, |listener: &ChatroomListener| {
        if let Some(handler) = &listener.on_chatroom_member_exit {
            handler(&text(account_id));
        }
    });
}

unsafe extern "C" fn on_chatroom_member_role_updated(
    previous_role: i32,
    member: sys::ChatroomMember,
    context: *mut c_void,
) {
    dispatch(context, |listener: &ChatroomListener| {
        if let Some(handler) = &listener.on_chatroom_member_role_updated {
            handler(
                ChatroomMemberRole::from(previous_role),
                &ChatroomMember::from_raw(&member),
            );
        }
    });
}

unsafe extern "C" fn on_chatroom_member_info_updated(
    member: sys::ChatroomMember,
    context: *mut c_void,
) {
    dispatch(context, |listener: &ChatroomListener| {
        if let Some(handler) = &listener.on_chatroom_member_info_updated {
            handler(&ChatroomMember::from_raw(&member));
        }
    });
}

unsafe extern "C" fn on_self_chat_banned_updated(chat_banned: u8, context: *mut c_void) {
    dispatch(context, |listener: &ChatroomListener| {
        if let Some(handler) = &listener.on_self_chat_banned_updated {
            handler(chat_banned != 0);
        }
    });
}

unsafe extern "C" fn on_self_temp_chat_banned_updated(
    temp_chat_banned: u8,
    temp_chat_banned_duration: u64,
    context: *mut c_void,
) {
    dispatch(context, |listener: &ChatroomListener| {
        if let Some(handler) = &listener.on_self_temp_chat_banned_updated {
            handler(temp_chat_banned != 0, temp_chat_banned_duration);
        }
    });
}

unsafe extern "C" fn on_chatroom_info_updated(
    chatroom_info: sys::ChatroomInfo,
    context: *mut c_void,
) {
    dispatch(context, |listener: &ChatroomListener| {
        if let Some(handler) = &listener.on_chatroom_info_updated {
            handler(&ChatroomInfo::from_raw(&chatroom_info));
        }
    });
}

unsafe extern "C" fn on_chatroom_chat_banned_updated(chat_banned: u8, context: *mut c_void) {
    dispatch(context, |listener: &ChatroomListener| {
        if let Some(handler) = &listener.on_chatroom_chat_banned_updated {
            handler(chat_banned != 0);
        }
    });
}

unsafe extern "C" fn on_message_revoked_notification(
    message_client_id: sys::StringView,
    message_time: u64,
    context: *mut c_void,
) {
    dispatch(context, |listener: &ChatroomListener| {
        if let Some(handler) = &listener.on_message_revoked_notification {
            handler(&text(message_client_id), message_time);
        }
    });
}

unsafe extern "C" fn on_chatroom_tags_updated(tags: sys::StringList, context: *mut c_void) {
    dispatch(context, |listener: &ChatroomListener| {
        if let Some(handler) = &listener.on_chatroom_tags_updated {
            let tags: Vec<String> = slice(tags.data, tags.len)
                .iter()
                .map(|v| text(*v))
                .collect();
            handler(&tags);
        }
    });
}

unsafe extern "C" fn on_send_message(message: sys::ChatroomMessage, context: *mut c_void) {
    dispatch(context, |listener: &ChatroomListener| {
        if let Some(handler) = &listener.on_send_message {
            handler(&ChatroomMessage::from_raw(&message));
        }
    });
}

pub(crate) unsafe extern "C" fn receive_send_chatroom_message_result(
    value: *const sys::SendChatroomMessageResult,
    user_data: *mut c_void,
) {
    request::result(
        user_data,
        value.as_ref(),
        |value| -> SendChatroomMessageResult { SendChatroomMessageResult::from_raw(value) },
    );
}
pub(crate) unsafe extern "C" fn receive_chatroom_member_list_result(
    value: *const sys::ChatroomMemberListResult,
    user_data: *mut c_void,
) {
    request::result(
        user_data,
        value.as_ref(),
        |value| -> ChatroomMemberListResult { ChatroomMemberListResult::from_raw(value) },
    );
}
pub(crate) unsafe extern "C" fn receive_chatroom_message_list(
    value: *const sys::ChatroomMessageList,
    user_data: *mut c_void,
) {
    request::result(user_data, value.as_ref(), |value| -> Vec<ChatroomMessage> {
        slice(value.data, value.len)
            .iter()
            .map(|v| ChatroomMessage::from_raw(v))
            .collect()
    });
}
pub(crate) unsafe extern "C" fn receive_chatroom_member_list(
    value: *const sys::ChatroomMemberList,
    user_data: *mut c_void,
) {
    request::result(user_data, value.as_ref(), |value| -> Vec<ChatroomMember> {
        slice(value.data, value.len)
            .iter()
            .map(|v| ChatroomMember::from_raw(v))
            .collect()
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsubscribing_during_dispatch_prevents_nested_events() {
        let (tx, rx) = std::sync::mpsc::channel();
        let listener = ChatroomListener {
            on_self_chat_banned_updated: Some(Box::new(move |value| tx.send(value).unwrap())),
            ..Default::default()
        };
        let mut context = std::ptr::null_mut();
        let cleanup = attach(listener, |raw| {
            context = raw;
            Ok(|| {})
        })
        .unwrap();
        let subscription = Subscription::new(cleanup);
        unsafe {
            let wants = has_listener;
            let event = sys::chatroom_event::SELF_CHAT_BANNED_UPDATED;
            assert_eq!(wants(event, context), 1);
            assert_eq!(wants(sys::chatroom_event::RECEIVE_MESSAGES, context), 0);
            dispatch(context, |current: &ChatroomListener| {
                subscription.unsubscribe();
                assert_eq!(wants(event, context), 0);
                on_self_chat_banned_updated(1, context);
                current.on_self_chat_banned_updated.as_ref().unwrap()(false);
            });
            assert_eq!(wants(event, context), 0);
            drop_listener(context);
        }
        assert_eq!(rx.try_iter().collect::<Vec<_>>(), [false]);
    }
}
