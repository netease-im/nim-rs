use crate::*;

// Inputs borrows each Arc only until submission returns. C++ retains its own clone.
pub(crate) fn credential(
    provider: &Option<ChatroomTokenProvider>,
    inputs: &Inputs,
) -> *const sys::ChatroomCredentialProvider {
    provider.as_ref().map_or(std::ptr::null(), |value| {
        inputs.keep(sys::ChatroomCredentialProvider {
            get: Some(get_credential),
            retain: Some(retain::<ChatroomTokenProvider>),
            release: Some(release::<ChatroomTokenProvider>),
            user_data: std::ptr::from_ref(value).cast_mut().cast(),
        })
    })
}

pub(crate) fn links(
    provider: &Option<ChatroomLinkProvider>,
    inputs: &Inputs,
) -> *const sys::ChatroomLinkProvider {
    provider.as_ref().map_or(std::ptr::null(), |value| {
        inputs.keep(sys::ChatroomLinkProvider {
            get: Some(get_links),
            retain: Some(retain::<ChatroomLinkProvider>),
            release: Some(release::<ChatroomLinkProvider>),
            user_data: std::ptr::from_ref(value).cast_mut().cast(),
        })
    })
}

unsafe extern "C" fn retain<T: Clone>(user_data: *mut c_void) -> *mut c_void {
    Box::into_raw(Box::new((*user_data.cast::<T>()).clone())).cast()
}

unsafe extern "C" fn release<T>(user_data: *mut c_void) {
    callback(|| drop(Box::from_raw(user_data.cast::<T>())));
}

unsafe extern "C" fn get_credential(
    room_id: sys::StringView,
    account: sys::StringView,
    write: unsafe extern "C" fn(sys::StringView, *mut c_void),
    context: *mut c_void,
    user_data: *mut c_void,
) {
    callback(|| {
        let provider = &*user_data.cast::<ChatroomTokenProvider>();
        if let Some(value) = provider(&text(room_id), &text(account)) {
            write(value.as_str().into(), context);
        }
    });
}

unsafe extern "C" fn get_links(
    room_id: sys::StringView,
    account: sys::StringView,
    write: unsafe extern "C" fn(sys::StringList, *mut c_void),
    context: *mut c_void,
    user_data: *mut c_void,
) {
    callback(|| {
        let provider = &*user_data.cast::<ChatroomLinkProvider>();
        let addresses = provider(&text(room_id), &text(account));
        let views: Vec<sys::StringView> =
            addresses.iter().map(|item| item.as_str().into()).collect();
        write(views.as_slice().into(), context);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    unsafe extern "C" fn copy_links(views: sys::StringList, context: *mut c_void) {
        *context.cast::<Vec<String>>() = slice(views.data, views.len)
            .iter()
            .map(|s| text(*s))
            .collect();
    }

    #[test]
    fn retained_provider_outlives_the_enter_params() {
        let provider: ChatroomLinkProvider = std::sync::Arc::new(|_, _| vec!["host:80".into()]);
        let weak = std::sync::Arc::downgrade(&provider);
        let original = Some(provider);
        let inputs = Inputs::default();
        let config = unsafe { &*links(&original, &inputs) };
        let retained = unsafe { config.retain.unwrap()(config.user_data) };
        drop(original);
        assert_eq!(weak.strong_count(), 1);
        let mut result = Vec::<String>::new();
        unsafe {
            config.get.unwrap()(
                "room".into(),
                "user".into(),
                copy_links,
                ptr(&mut result),
                retained,
            );
            config.release.unwrap()(retained);
        }
        assert_eq!(result, ["host:80"]);
        assert_eq!(weak.strong_count(), 0);
        assert!(credential(&None, &inputs).is_null());
    }
}
