use crate::local_conversation_service::LISTENERS;
use crate::*;
use listener::dispatch;

#[test]
fn only_convert_requested_local_conversation_events() {
    use sys::local_conversation_event::{CONVERSATION_CHANGED, CONVERSATION_CREATED};
    let registration_id = listener::next_id();
    let wants = |registration_id: u64, event| unsafe {
        has_listener(
            event,
            std::ptr::from_ref(&registration_id).cast_mut().cast(),
        )
    };
    assert_eq!(wants(registration_id, CONVERSATION_CHANGED), 0);
    let subscription = listener::subscribe(
        &LISTENERS,
        registration_id,
        LocalConversationListener {
            on_conversation_changed: Some(Box::new(|_| {})),
            ..Default::default()
        },
    );
    assert_eq!(wants(registration_id, CONVERSATION_CHANGED), 1);
    assert_eq!(wants(registration_id, CONVERSATION_CREATED), 0);
    assert_eq!(wants(registration_id, -1), 0);
    drop(subscription);
    assert_eq!(wants(registration_id, CONVERSATION_CHANGED), 0);
}

pub(crate) fn local_conversation_listener(
    user_data: *mut c_void,
) -> sys::LocalConversationListener {
    sys::LocalConversationListener {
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
    use sys::local_conversation_event::*;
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
    conversation: sys::LocalConversation,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let conversation: LocalConversation = LocalConversation::from_raw(&conversation);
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
    conversation_list: sys::LocalConversationList,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let conversation_list: Vec<LocalConversation> =
        slice(conversation_list.data, conversation_list.len)
            .iter()
            .map(|v| LocalConversation::from_raw(v))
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
    filter: sys::LocalConversationFilter,
    unread_count: u32,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let filter: LocalConversationFilter = LocalConversationFilter::from_raw(&filter);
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
pub(crate) unsafe extern "C" fn receive_local_conversation_result(
    value: *const sys::LocalConversationResult,
    user_data: *mut c_void,
) {
    request::result(
        user_data,
        value.as_ref(),
        |value| -> LocalConversationResult { LocalConversationResult::from_raw(value) },
    );
}
pub(crate) unsafe extern "C" fn receive_local_conversation(
    value: *const sys::LocalConversation,
    user_data: *mut c_void,
) {
    request::result(user_data, value.as_ref(), |value| -> LocalConversation {
        LocalConversation::from_raw(value)
    });
}
pub(crate) unsafe extern "C" fn receive_local_conversation_list(
    value: *const sys::LocalConversationList,
    user_data: *mut c_void,
) {
    request::result(
        user_data,
        value.as_ref(),
        |value| -> Vec<LocalConversation> {
            slice(value.data, value.len)
                .iter()
                .map(|v| LocalConversation::from_raw(v))
                .collect()
        },
    );
}
