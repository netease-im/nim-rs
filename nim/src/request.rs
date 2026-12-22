use crate::*;
use futures_channel::oneshot;
use std::sync::{Arc, Weak};

/// 上传或下载进度回调。SDK 线程传入 0 到 100 的百分比，回调应尽快返回。
/// 进度参数传入 `None` 时不向 SDK 注册进度回调。
/// 请求完成或调用方丢弃 Future 后忽略后续进度，在途回调仍可执行。
///
/// # 示例
///
/// ```
/// let progress: nim::ProgressCallback = Box::new(|percent| assert!(percent <= 100));
/// progress(50);
/// ```
pub type ProgressCallback = Box<dyn Fn(u32) + Send + Sync>;

// The bridge serializes completion against progress and consumes user_data once.
// The future alone keeps the progress handler alive.
struct Pending<T> {
    sender: oneshot::Sender<Result<T>>,
    progress: Option<Weak<dyn Fn(u32) + Send + Sync>>,
}
impl<T> Pending<T> {
    fn into_raw(self) -> *mut c_void {
        Box::into_raw(Box::new(self)).cast()
    }
}

pub(crate) type Failure = Option<unsafe extern "C" fn(*const sys::Error, *mut c_void)>;
type Progress = Option<unsafe extern "C" fn(u32, *mut c_void)>;

pub(crate) async fn send<T: Send + 'static>(
    submit: impl FnOnce(Failure, *mut c_void),
) -> Result<T> {
    run(None, None, |failure, _, data| submit(failure, data)).await
}

pub(crate) async fn run<T: Send + 'static>(
    instance_id: Option<u32>,
    handler: Option<ProgressCallback>,
    submit: impl FnOnce(Failure, Progress, *mut c_void),
) -> Result<T> {
    if IN_CALLBACK.get() {
        return Err(Error::new(
            ErrorCode::IllegalState,
            "schedule requests outside SDK callbacks",
        ));
    }
    let (sender, receiver) = oneshot::channel();
    let handler: Option<Arc<dyn Fn(u32) + Send + Sync>> = handler.map(Arc::from);
    let start = || {
        let pending = Pending {
            sender,
            progress: handler.as_ref().map(Arc::downgrade),
        };
        let on_progress: Progress = if handler.is_some() {
            Some(progress::<T>)
        } else {
            None
        };
        submit(Some(failure::<T>), on_progress, pending.into_raw());
        Ok(())
    };
    if let Some(id) = instance_id {
        chatroom_client::with_instance(id, start)?
    } else {
        with_service(start)?
    };
    receiver
        .await
        .map_err(|_| Error::new(ErrorCode::Cancelled, "request cancelled"))?
}

// All three callbacks for a submission must use the same T as run().
pub(crate) unsafe fn complete<T: Send + 'static>(
    user_data: *mut c_void,
    result: impl FnOnce() -> Result<T>,
) {
    let pending = Box::from_raw(user_data.cast::<Pending<T>>());
    callback(move || {
        if !pending.sender.is_canceled() {
            let _ = pending.sender.send(result());
        }
    });
}

pub(crate) unsafe fn result<T: Send + 'static, V>(
    user_data: *mut c_void,
    value: Option<&V>,
    convert: impl FnOnce(&V) -> T,
) {
    complete(user_data, || {
        value
            .map(convert)
            .ok_or_else(|| Error::new(ErrorCode::Internal, "missing native result"))
    });
}

pub(crate) unsafe extern "C" fn done(user_data: *mut c_void) {
    complete(user_data, || Ok(()));
}

unsafe extern "C" fn failure<T: Send + 'static>(error: *const sys::Error, user_data: *mut c_void) {
    complete::<T>(user_data, || Err(error_from(&*error)));
}

unsafe extern "C" fn progress<T: Send + 'static>(percent: u32, user_data: *mut c_void) {
    let pending = &*user_data.cast::<Pending<T>>();
    if let Some(handler) = pending.progress.as_ref().and_then(Weak::upgrade) {
        callback(move || handler(percent));
    }
}

pub(crate) unsafe extern "C" fn string_bool_map(
    value: *const sys::StringBoolMap,
    user_data: *mut c_void,
) {
    result(
        user_data,
        value.as_ref(),
        |value| -> BTreeMap<String, bool> {
            slice(value.data, value.len)
                .iter()
                .map(|v| (text(v.key), v.value != 0))
                .collect()
        },
    );
}

pub(crate) unsafe extern "C" fn count(value: u32, user_data: *mut c_void) {
    complete::<u32>(user_data, || Ok(value));
}

pub(crate) unsafe extern "C" fn strings(value: sys::StringList, user_data: *mut c_void) {
    complete::<Vec<String>>(user_data, || {
        Ok(slice(value.data, value.len)
            .iter()
            .map(|v| text(*v))
            .collect())
    });
}

pub(crate) unsafe extern "C" fn boolean(value: u8, user_data: *mut c_void) {
    complete::<bool>(user_data, || Ok(value != 0));
}

pub(crate) unsafe extern "C" fn conversation_operation_result_list(
    value: *const sys::ConversationOperationResultList,
    user_data: *mut c_void,
) {
    result(
        user_data,
        value.as_ref(),
        |value| -> Vec<ConversationOperationResult> {
            slice(value.data, value.len)
                .iter()
                .map(|v| ConversationOperationResult::from_raw(v))
                .collect()
        },
    );
}

pub(crate) unsafe extern "C" fn timestamp(value: i64, user_data: *mut c_void) {
    complete::<i64>(user_data, || Ok(value));
}

pub(crate) unsafe extern "C" fn send_message_result(
    value: *const sys::SendMessageResult,
    user_data: *mut c_void,
) {
    result(user_data, value.as_ref(), |value| -> SendMessageResult {
        SendMessageResult::from_raw(value)
    });
}

pub(crate) unsafe extern "C" fn string(value: sys::StringView, user_data: *mut c_void) {
    complete::<String>(user_data, || Ok(text(value)));
}

pub(crate) unsafe extern "C" fn count64(value: u64, user_data: *mut c_void) {
    complete::<u64>(user_data, || Ok(value));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn receive<T>(deliver: impl FnOnce(*mut c_void)) -> T {
        let (sender, mut receiver) = oneshot::channel::<Result<T>>();
        deliver(
            Pending {
                sender,
                progress: None,
            }
            .into_raw(),
        );
        receiver.try_recv().unwrap().unwrap().unwrap()
    }

    #[test]
    fn scalar_callbacks_preserve_width_and_sign() {
        unsafe {
            receive::<()>(|data| done(data));
            assert_eq!(receive::<u32>(|data| count(u32::MAX, data)), u32::MAX);
            assert_eq!(receive::<u64>(|data| count64(u64::MAX, data)), u64::MAX);
            assert_eq!(receive::<i64>(|data| timestamp(-1, data)), -1);
            assert!(receive::<bool>(|data| boolean(1, data)));
        }
    }

    #[test]
    fn borrowed_values_are_copied_before_returning() {
        let value = receive::<String>(|data| unsafe {
            let path = String::from("saved.txt");
            string(path.as_str().into(), data);
        });
        assert_eq!(value, "saved.txt");
        let accounts = receive::<Vec<String>>(|data| unsafe {
            let entries = [sys::StringView::from("alice"), sys::StringView::from("")];
            strings(entries.as_slice().into(), data);
        });
        assert_eq!(accounts, ["alice", ""]);
        let flags = receive::<BTreeMap<String, bool>>(|data| unsafe {
            let pair = sys::StringBoolMapPair {
                key: "alice".into(),
                value: 1,
            };
            string_bool_map(
                &sys::StringBoolMap {
                    data: &pair,
                    len: 1,
                },
                data,
            );
        });
        assert!(flags["alice"]);
    }

    #[test]
    fn shared_results_preserve_message_fields_and_partial_failures() {
        let sent = receive::<SendMessageResult>(|data| unsafe {
            let message = Message {
                text: "message".into(),
                message_server_id: "42".into(),
                ..Default::default()
            };
            let inputs = Inputs::default();
            let result = sys::SendMessageResult {
                message: message.to_raw(&inputs),
                antispam_result: "".into(),
                client_antispam_result: std::ptr::null(),
            };
            send_message_result(&result, data);
        });
        assert_eq!(sent.message.message_server_id, "42");
        assert_eq!(sent.message.text, "message");
        assert_eq!(sent.antispam_result.as_deref(), Some(""));
        let failed = receive::<Vec<ConversationOperationResult>>(|data| unsafe {
            let item = sys::ConversationOperationResult {
                conversation_id: "alice|1|bob".into(),
                error: sys::Error {
                    code: 191004,
                    desc: "invalid".into(),
                    detail: sys::StringMap {
                        data: std::ptr::null(),
                        len: 0,
                    },
                },
            };
            conversation_operation_result_list(
                &sys::ConversationOperationResultList {
                    data: &item,
                    len: 1,
                },
                data,
            );
        });
        assert_eq!(failed[0].conversation_id, "alice|1|bob");
        assert_eq!(failed[0].error.code, 191004);
    }

    #[test]
    fn synchronous_failure_copies_the_error() {
        let (sender, mut receiver) = oneshot::channel();
        let context = Pending::<()> {
            sender,
            progress: None,
        }
        .into_raw();
        {
            let desc = String::from("invalid option");
            let error = sys::Error {
                code: 191004,
                desc: desc.as_str().into(),
                detail: sys::StringMap {
                    data: std::ptr::null(),
                    len: 0,
                },
            };
            unsafe { failure::<()>(&error, context) };
        }
        let error = receiver.try_recv().unwrap().unwrap().unwrap_err();
        assert_eq!(error.code, 191004);
        assert_eq!(error.desc, "invalid option");
    }

    #[test]
    fn dropping_future_discards_late_progress_and_result() {
        let (tx, rx) = std::sync::mpsc::channel();
        let handler: Arc<dyn Fn(u32) + Send + Sync> = Arc::new(move |n| tx.send(n).unwrap());
        let (sender, receiver) = oneshot::channel();
        let context = Pending::<u64> {
            sender,
            progress: Some(Arc::downgrade(&handler)),
        }
        .into_raw();
        unsafe { progress::<u64>(42, context) };
        assert_eq!(rx.try_recv().unwrap(), 42);
        drop((receiver, handler));
        unsafe { progress::<u64>(100, context) };
        assert!(rx.try_recv().is_err());
        let mut converted = false;
        unsafe {
            complete(context, || {
                converted = true;
                Ok(4_u64)
            })
        };
        assert!(!converted);
    }
}
