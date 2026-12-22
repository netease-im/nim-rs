use crate::conversation_service::LISTENERS;
use crate::*;
use listener::dispatch;

pub(crate) fn conversation_listener(user_data: *mut c_void) -> sys::ConversationListener {
    sys::ConversationListener {
        has_listener: Some(has_listener),
        on_sync_started: Some(on_sync_started),
        on_sync_finished: Some(on_sync_finished),
        on_sync_failed: Some(on_sync_failed),
        on_conversation_created: Some(on_conversation_created),
        on_conversation_deleted: Some(on_conversation_deleted),
        on_conversation_changed: Some(on_conversation_changed),
        on_total_unread_count_changed: Some(on_total_unread_count_changed),
        on_unread_count_changed_by_filter: Some(on_unread_count_changed_by_filter),
        on_conversation_read_time_updated: Some(on_conversation_read_time_updated),
        release: Some(listener::release_registration_id),
        user_data,
    }
}

unsafe extern "C" fn has_listener(event: i32, user_data: *mut c_void) -> u8 {
    let registration_id = *user_data.cast::<u64>();
    use sys::conversation_event::*;
    listener::interested(&LISTENERS, registration_id, |l| match event {
        SYNC_STARTED => l.on_sync_started.is_some(),
        SYNC_FINISHED => l.on_sync_finished.is_some(),
        SYNC_FAILED => l.on_sync_failed.is_some(),
        CONVERSATION_CREATED => l.on_conversation_created.is_some(),
        CONVERSATION_DELETED => l.on_conversation_deleted.is_some(),
        CONVERSATION_CHANGED => l.on_conversation_changed.is_some(),
        TOTAL_UNREAD_COUNT_CHANGED => l.on_total_unread_count_changed.is_some(),
        UNREAD_COUNT_CHANGED_BY_FILTER => l.on_unread_count_changed_by_filter.is_some(),
        CONVERSATION_READ_TIME_UPDATED => l.on_conversation_read_time_updated.is_some(),
        _ => false,
    }) as u8
}

unsafe extern "C" fn on_sync_started(user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_sync_started {
            f();
        }
    });
}
unsafe extern "C" fn on_sync_finished(user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_sync_finished {
            f();
        }
    });
}
unsafe extern "C" fn on_sync_failed(error: sys::Error, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    let error: Error = error_from(&error);
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_sync_failed {
            f(&error);
        }
    });
}
unsafe extern "C" fn on_conversation_created(
    conversation: sys::Conversation,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let conversation: Conversation = Conversation::from_raw(&conversation);
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_conversation_created {
            f(&conversation);
        }
    });
}
unsafe extern "C" fn on_conversation_deleted(
    conversation_ids: sys::StringList,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let conversation_ids: Vec<String> = slice(conversation_ids.data, conversation_ids.len)
        .iter()
        .map(|v| text(*v))
        .collect();
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_conversation_deleted {
            f(&conversation_ids);
        }
    });
}
unsafe extern "C" fn on_conversation_changed(
    conversation_list: sys::ConversationList,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let conversation_list: Vec<Conversation> = slice(conversation_list.data, conversation_list.len)
        .iter()
        .map(|v| Conversation::from_raw(v))
        .collect();
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_conversation_changed {
            f(&conversation_list);
        }
    });
}
unsafe extern "C" fn on_total_unread_count_changed(unread_count: u32, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    let unread_count: u32 = unread_count;
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_total_unread_count_changed {
            f(unread_count);
        }
    });
}
unsafe extern "C" fn on_unread_count_changed_by_filter(
    filter: sys::ConversationFilter,
    unread_count: u32,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let filter: ConversationFilter = ConversationFilter::from_raw(&filter);
    let unread_count: u32 = unread_count;
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_unread_count_changed_by_filter {
            f(&filter, unread_count);
        }
    });
}
unsafe extern "C" fn on_conversation_read_time_updated(
    conversation_id: sys::StringView,
    read_time: i64,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let conversation_id: String = text(conversation_id);
    let read_time: i64 = read_time;
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_conversation_read_time_updated {
            f(&conversation_id, read_time);
        }
    });
}
pub(crate) unsafe extern "C" fn receive_conversation(
    value: *const sys::Conversation,
    user_data: *mut c_void,
) {
    request::result(user_data, value.as_ref(), |value| -> Conversation {
        Conversation::from_raw(value)
    });
}
pub(crate) unsafe extern "C" fn receive_conversation_result(
    value: *const sys::ConversationResult,
    user_data: *mut c_void,
) {
    request::result(user_data, value.as_ref(), |value| -> ConversationResult {
        ConversationResult::from_raw(value)
    });
}
pub(crate) unsafe extern "C" fn receive_conversation_list(
    value: *const sys::ConversationList,
    user_data: *mut c_void,
) {
    request::result(user_data, value.as_ref(), |value| -> Vec<Conversation> {
        slice(value.data, value.len)
            .iter()
            .map(|v| Conversation::from_raw(v))
            .collect()
    });
}
