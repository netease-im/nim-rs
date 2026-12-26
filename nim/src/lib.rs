//! 网易云信 IM 和聊天室客户端及业务服务。
//!
//! 调用 [`Client::init`] 初始化进程级客户端，通过 [`InitOption`] 设置 App Key
//! 和本地数据目录。运行时需能加载与头文件匹配的原生 SDK 及依赖库。
//!
//! # 登录和退出
//!
//! 以下示例可在应用的异步任务中调用。请使用业务服务端签发的用户令牌。
//! 需要监听状态变化时，在登录之前通过 [`LoginService::subscribe`] 创建事件流。
//!
//! ```no_run
//! use nim::{Client, InitOption, LoginOption, Result};
//!
//! async fn session(app_key: String, data_dir: String, account: &str, token: &str) -> Result<()> {
//!     Client::init(InitOption {
//!         app_key,
//!         app_data_path: data_dir,
//!         ..Default::default()
//!     })?;
//!     let result = async {
//!         let service = Client::login_service()?;
//!         service.login(account, token, LoginOption::default()).await?;
//!         // Use the signed-in client here.
//!         service.logout().await
//!     }.await;
//!     result.and(Client::uninit())
//! }
//! ```
//!
//! # 事件流和错误
//!
//! 通过 [`EventStream`] 逐条消费事件，通过 [`StateStream`] 观察最新状态。
//! 业务代码在消费流的任务中执行。凭据提供器等同步回调仍在 SDK 线程执行，请尽快返回。
//! [`Error`] 保留原始错误码、描述和详情，已知数值见 [`ErrorCode`]。
#![deny(missing_docs, rustdoc::broken_intra_doc_links)]

use nim_sys as sys;
use std::cell::Cell;
use std::collections::BTreeMap;
use std::ffi::c_void;
use std::sync::{atomic::Ordering, Mutex, MutexGuard};

// 仅用于原生回调或查询返回的枚举。FFI 传递 i32，未知值也必须能安全往返。
macro_rules! native_enum {
    ($(#[$doc:meta])* pub enum $name:ident {
        $($(#[$item:meta])* $key:ident = $value:literal,)+
    }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
        #[repr(i32)]
        pub enum $name {
            $($(#[$item])* $key = $value,)+
            /// 当前绑定尚未定义的原生值。匹配时可读取原值，也可用 `i32::from` 取回。
            Unrecognized(i32),
        }

        impl From<i32> for $name {
            fn from(value: i32) -> Self {
                match value {
                    $($value => Self::$key,)+
                    other => Self::Unrecognized(other),
                }
            }
        }

        impl From<$name> for i32 {
            fn from(value: $name) -> Self {
                match value {
                    $($name::$key => $value,)+
                    $name::Unrecognized(other) => other,
                }
            }
        }
    };
}

// Each native callback owns a sender. Releasing the last callback closes the stream.
macro_rules! forward {
    ($tx:ident, || $event:expr $(,)?) => {{
        let sender = $tx.clone();
        Some(Box::new(move || sender.send_with(|| $event)))
    }};
    ($tx:ident, |$($arg:ident),*| $event:expr $(,)?) => {{
        let sender = $tx.clone();
        Some(Box::new(move |$($arg),*| sender.send_with(|| $event)))
    }};
}

mod event_stream;
#[cfg(test)]
mod event_tests;
pub use event_stream::EventStream;
mod state_stream;
pub use state_stream::StateStream;
mod ai_request;
pub use ai_request::AIResponseStream;
mod ai_callbacks;
mod ai_convert;
mod ai_define;
mod ai_service;
mod chatroom_callbacks;
mod chatroom_client;
mod chatroom_client_callbacks;
mod chatroom_client_define;
mod chatroom_convert;
mod chatroom_define;
mod chatroom_dispatch;
mod chatroom_provider;
mod chatroom_queue_callbacks;
mod chatroom_queue_convert;
mod chatroom_queue_define;
mod chatroom_queue_service;
mod chatroom_service;
mod chatroom_session;
mod chatroom_session_callbacks;
mod chatroom_session_convert;
mod chatroom_session_define;
mod client;
mod client_define;
mod common_define;
mod conversation_callbacks;
mod conversation_convert;
mod conversation_define;
mod conversation_dispatch;
mod conversation_group_callbacks;
mod conversation_group_convert;
mod conversation_group_define;
mod conversation_group_service;
mod conversation_service;
mod error_codes;
mod friend_callbacks;
mod friend_convert;
mod friend_define;
mod friend_service;
mod listener;
mod local_conversation_callbacks;
mod local_conversation_convert;
mod local_conversation_define;
mod local_conversation_dispatch;
mod local_conversation_service;
mod login_callbacks;
mod login_define;
mod login_service;
mod message_callbacks;
mod message_convert;
mod message_creator;
mod message_define;
mod message_dispatch;
mod message_interactions;
mod message_operation_define;
mod message_parser;
mod message_parser_callbacks;
mod message_service;
mod native_callback;
mod notification_callbacks;
mod notification_convert;
mod notification_define;
mod notification_service;
mod passthrough_callbacks;
mod passthrough_define;
mod passthrough_service;
mod request;
#[cfg(test)]
mod service_tests;
mod setting_callbacks;
mod setting_convert;
mod setting_define;
mod setting_service;
mod shared_attachment_convert;
mod shared_attachment_define;
mod shared_convert;
mod shared_define;
mod shared_message_define;
mod shared_notification_convert;
mod shared_notification_define;
mod signalling_callbacks;
mod signalling_convert;
mod signalling_define;
mod signalling_service;
mod statistics_callbacks;
mod statistics_convert;
mod statistics_define;
mod statistics_service;
mod storage_convert;
mod storage_define;
mod storage_service;
mod subscription_callbacks;
mod subscription_define;
mod subscription_service;
mod team_callbacks;
mod team_convert;
mod team_define;
mod team_dispatch;
mod team_join;
mod team_query;
mod team_service;
mod topic_callbacks;
mod topic_convert;
mod topic_define;
mod topic_service;
mod user_callbacks;
mod user_convert;
mod user_define;
mod user_service;
pub use ai_callbacks::*;
pub use ai_define::*;
pub use chatroom_callbacks::*;
pub use chatroom_client_callbacks::*;
pub use chatroom_client_define::*;
pub use chatroom_define::*;
pub use chatroom_queue_callbacks::*;
pub use chatroom_queue_define::*;
pub use chatroom_session_callbacks::*;
pub use chatroom_session_define::*;
pub use client_define::*;
pub use common_define::*;
pub use conversation_callbacks::*;
pub use conversation_define::*;
pub use conversation_group_callbacks::*;
pub use conversation_group_define::*;
pub use error_codes::*;
pub use friend_callbacks::*;
pub use friend_define::*;
pub use local_conversation_callbacks::*;
pub use local_conversation_define::*;
pub use login_callbacks::*;
pub use login_define::*;
pub use message_callbacks::*;
pub use message_define::*;
pub use message_operation_define::*;
pub use message_parser_callbacks::*;
pub use notification_callbacks::*;
pub use notification_define::*;
pub use passthrough_callbacks::*;
pub use passthrough_define::*;
pub use setting_callbacks::*;
pub use setting_define::*;
pub use shared_attachment_define::*;
pub use shared_define::*;
pub use shared_message_define::*;
pub use shared_notification_define::*;
pub use signalling_callbacks::*;
pub use signalling_define::*;
pub use statistics_callbacks::*;
pub use statistics_define::*;
pub use storage_define::*;
pub use subscription_callbacks::*;
pub use subscription_define::*;
pub use team_callbacks::*;
pub use team_define::*;
pub use topic_callbacks::*;
pub use topic_define::*;
pub use user_callbacks::*;
pub use user_define::*;

use login_service::{client_from, kicked_from};
pub use request::ProgressCallback;

type RefHandler<T> = Box<dyn Fn(&T) + Send + Sync>;

fn optional_view(value: Option<&str>) -> sys::StringView {
    value.map(sys::StringView::from).unwrap_or_default()
}
unsafe fn optional_text(s: sys::StringView) -> Option<String> {
    (!s.data.is_null()).then(|| text(s))
}

fn with_service<T>(f: impl FnOnce() -> Result<T>) -> Result<T> {
    let active = active()?;
    if !*active {
        return Err(Error::new(ErrorCode::Misuse, "client not initialized"));
    }
    f()
}

// Serialize native calls against uninit, never hold this across await.
static ACTIVE: Mutex<bool> = Mutex::new(false);
thread_local! { static IN_CALLBACK:Cell<bool>=const { Cell::new(false) }; }

fn callback(f: impl FnOnce()) {
    let previous = IN_CALLBACK.replace(true);
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
    IN_CALLBACK.set(previous);
}

fn active() -> Result<MutexGuard<'static, bool>> {
    // A native callback must never wait for the thread joining it.
    if IN_CALLBACK.get() {
        ACTIVE
            .try_lock()
            .map_err(|_| Error::new(ErrorCode::IllegalState, "client busy during callback"))
    } else {
        Ok(ACTIVE.lock().unwrap())
    }
}

fn ptr<T>(out: &mut T) -> *mut c_void {
    std::ptr::from_mut(out).cast()
}

fn check(error: sys::Error) -> Result<()> {
    if error.code == 200 {
        Ok(())
    } else {
        Err(unsafe { error_from(&error) })
    }
}

// Native views are valid only within the originating callback.
unsafe fn slice<'a, T>(p: *const T, n: usize) -> &'a [T] {
    if n == 0 {
        &[]
    } else {
        std::slice::from_raw_parts(p, n)
    }
}
unsafe fn text(s: sys::StringView) -> String {
    String::from_utf8_lossy(slice(s.data, s.len)).into_owned()
}
unsafe fn error_from(e: &sys::Error) -> Error {
    Error {
        code: e.code,
        desc: text(e.desc),
        detail: slice(e.detail.data, e.detail.len)
            .iter()
            .map(|p| (text(p.key), text(p.value)))
            .collect(),
    }
}

// Own nested arrays and optional records until the native call has copied them.
// String views borrow the original Rust arguments; they are never serialized.
#[derive(Default)]
struct Inputs(std::cell::RefCell<Vec<Box<dyn std::any::Any>>>);
impl Inputs {
    fn keep<T: 'static>(&self, value: T) -> *const T {
        let value = Box::new(value);
        let ptr = std::ptr::from_ref(value.as_ref());
        self.0.borrow_mut().push(value);
        ptr
    }
    fn list<T: 'static>(&self, items: Vec<T>) -> *const T {
        let ptr = items.as_ptr();
        self.0.borrow_mut().push(Box::new(items));
        ptr
    }
}
