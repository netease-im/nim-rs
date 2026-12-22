use crate::*;
use std::collections::BTreeMap;
use std::sync::atomic::AtomicU64;
use std::sync::{Arc, Mutex};

pub(crate) fn next_id() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

type Remove = Box<dyn FnOnce() + Send>;

pub(crate) struct Subscribers<T> {
    entries: Mutex<BTreeMap<u64, (u64, Arc<T>)>>,
    native: Mutex<Option<(u64, Remove)>>,
}

impl<T> Subscribers<T> {
    pub(crate) fn contains(&self, predicate: impl Fn(&T) -> bool) -> bool {
        self.entries
            .lock()
            .unwrap()
            .values()
            .any(|(_, listener)| predicate(listener))
    }

    pub(crate) const fn new() -> Self {
        Self {
            entries: Mutex::new(BTreeMap::new()),
            native: Mutex::new(None),
        }
    }
}

pub(crate) static LOGIN: Subscribers<LoginListener> = Subscribers::new();
static DETAIL: Subscribers<LoginDetailListener> = Subscribers::new();

pub(crate) unsafe extern "C" fn release_registration_id(user_data: *mut c_void) {
    drop(Box::from_raw(user_data.cast::<u64>()));
}

// Callers supply the callback table and handle functions for the same listener.
pub(crate) unsafe fn subscribe_native<T: Send + Sync + 'static, L, H: 'static>(
    table: &'static Subscribers<T>,
    listener: T,
    callbacks: fn(*mut c_void) -> L,
    add: unsafe extern "C" fn(*const L, *mut *mut H) -> sys::Error,
    remove: unsafe extern "C" fn(*const H) -> sys::Error,
    release: unsafe extern "C" fn(*mut H),
) -> Result<Subscription> {
    // Keep the last reference outside the lifecycle lock if registration fails.
    let listener = Arc::new(listener);
    with_service(|| {
        subscribe_with(table, &listener, |registration_id| {
            // A queued event from a detached listener must not reach a later registration.
            let callbacks = callbacks(Box::into_raw(Box::new(registration_id)).cast());
            let mut raw = std::ptr::null_mut();
            check(add(&callbacks, &mut raw))?;
            let handle = native_callback::Handle::new(raw, release)?;
            Ok(Box::new(move || {
                let _ = check(remove(handle.as_ptr()));
            }))
        })
    })
}

fn subscribe_with<T: Send + Sync + 'static>(
    table: &'static Subscribers<T>,
    listener: &Arc<T>,
    install: impl FnOnce(u64) -> Result<Remove>,
) -> Result<Subscription> {
    let id = next_id();
    let sender = native_callback::cleanup_sender()?;
    let registration = table.native.lock().unwrap().as_ref().map(|(key, _)| *key);
    table
        .entries
        .lock()
        .unwrap()
        .insert(id, (registration.unwrap_or(id), Arc::clone(listener)));
    if registration.is_none() {
        match install(id) {
            Ok(remove) => *table.native.lock().unwrap() = Some((id, remove)),
            Err(error) => {
                table.entries.lock().unwrap().remove(&id);
                return Err(error);
            }
        }
    }

    Ok(Subscription::new(move || {
        let (removed, last) = {
            let mut entries = table.entries.lock().unwrap();
            (entries.remove(&id), entries.is_empty())
        };
        let Some((registration_id, _listener)) = removed else {
            return;
        };
        if last {
            native_callback::run_cleanup(&sender, move || {
                // Shutdown clears the table under the same lock. A new listener may already exist.
                let Ok(_guard) = active() else { return };
                if table.entries.lock().unwrap().is_empty() {
                    let native = table
                        .native
                        .lock()
                        .unwrap()
                        .take_if(|(id, _)| *id == registration_id);
                    if let Some((_, remove)) = native {
                        remove();
                    }
                }
            });
        }
    }))
}

#[cfg(test)]
pub(crate) fn subscribe<T: Send + Sync + 'static>(
    table: &'static Subscribers<T>,
    registration_id: u64,
    listener: T,
) -> Subscription {
    let id = next_id();
    table
        .entries
        .lock()
        .unwrap()
        .insert(id, (registration_id, Arc::new(listener)));
    Subscription::new(move || {
        // User captures may own other subscriptions. Release them outside the lock.
        let removed = table.entries.lock().unwrap().remove(&id);
        drop(removed);
    })
}

pub(crate) fn clear_listeners() {
    clear(&LOGIN);
    clear(&DETAIL);
    clear(&conversation_service::LISTENERS);
    clear(&local_conversation_service::LISTENERS);
    clear(&conversation_group_service::LISTENERS);
    clear(&message_service::LISTENERS);
    clear(&notification_service::LISTENERS);
    clear(&team_service::LISTENERS);
    clear(&setting_service::LISTENERS);
    clear(&user_service::LISTENERS);
    clear(&friend_service::LISTENERS);
    clear(&ai_service::LISTENERS);
    clear(&signalling_service::LISTENERS);
    clear(&statistics_service::LISTENERS);
    clear(&topic_service::LISTENERS);
    clear(&passthrough_service::LISTENERS);
    clear(&subscription_service::LISTENERS);
}

impl LoginService {
    /// 订阅 [`LoginEvent`]。每次调用返回独立的有界事件流，丢弃流即退订。
    /// 客户端未初始化、实例失效或原生注册失败时返回错误。慢消费者处理见 [`EventStream`]。
    ///
    /// ```no_run
    /// use futures_util::StreamExt;
    /// use nim::{LoginService, LoginEvent, Result};
    ///
    /// async fn watch(service: &LoginService, mut handle: impl FnMut(LoginEvent)) -> Result<()> {
    ///     let mut events = service.subscribe()?;
    ///     while let Some(event) = events.next().await {
    ///         handle(event?);
    ///     }
    ///     Ok(())
    /// }
    /// ```
    pub fn subscribe(&self) -> Result<EventStream<LoginEvent>> {
        let (tx, stream) = event_stream::channel();
        let subscription = self.subscribe_listener(LoginListener::events(tx))?;
        Ok(stream.attach(subscription))
    }

    pub(crate) fn subscribe_listener(&self, listener: LoginListener) -> Result<Subscription> {
        unsafe {
            subscribe_native(
                &LOGIN,
                listener,
                login_listener,
                sys::nim_auth_service_add_login_listener,
                sys::nim_auth_service_remove_login_listener,
                sys::nim_auth_service_release_login_listener,
            )
        }
    }

    /// 订阅 [`LoginDetailEvent`]。每次调用返回独立的有界事件流，丢弃流即退订。
    /// 客户端未初始化、实例失效或原生注册失败时返回错误。慢消费者处理见 [`EventStream`]。
    ///
    /// ```no_run
    /// use futures_util::StreamExt;
    /// use nim::{LoginService, LoginDetailEvent, Result};
    ///
    /// async fn watch(service: &LoginService, mut handle: impl FnMut(LoginDetailEvent)) -> Result<()> {
    ///     let mut events = service.subscribe_detail()?;
    ///     while let Some(event) = events.next().await {
    ///         handle(event?);
    ///     }
    ///     Ok(())
    /// }
    /// ```
    pub fn subscribe_detail(&self) -> Result<EventStream<LoginDetailEvent>> {
        let (tx, stream) = event_stream::channel();
        let subscription = self.subscribe_detail_listener(LoginDetailListener::events(tx))?;
        Ok(stream.attach(subscription))
    }

    pub(crate) fn subscribe_detail_listener(
        &self,
        listener: LoginDetailListener,
    ) -> Result<Subscription> {
        unsafe {
            subscribe_native(
                &DETAIL,
                listener,
                login_detail_listener,
                sys::nim_auth_service_add_login_detail_listener,
                sys::nim_auth_service_remove_login_detail_listener,
                sys::nim_auth_service_release_login_detail_listener,
            )
        }
    }
}

// Native callbacks may already be queued when a client shuts down.
pub(crate) fn interested<T>(
    table: &Subscribers<T>,
    registration_id: u64,
    accepts: impl Fn(&T) -> bool,
) -> bool {
    table
        .entries
        .lock()
        .unwrap()
        .values()
        .any(|(owner, l)| *owner == registration_id && accepts(l))
}
pub(crate) fn dispatch<T>(table: &Subscribers<T>, registration_id: u64, notify: impl Fn(&T)) {
    let listeners: Vec<_> = table
        .entries
        .lock()
        .unwrap()
        .values()
        .filter(|(owner, _)| *owner == registration_id)
        .map(|(_, listener)| Arc::clone(listener))
        .collect();
    for listener in listeners {
        let notify = &notify;
        callback(move || notify(&listener));
    }
}

pub(crate) fn login_listener(user_data: *mut c_void) -> sys::LoginListener {
    sys::LoginListener {
        has_listener: Some(has_listener),
        on_login_status: Some(on_login_status),
        on_login_failed: Some(on_login_failed),
        on_kicked_offline: Some(on_kicked_offline),
        on_login_client_changed: Some(on_login_client_changed),
        release: Some(listener::release_registration_id),
        user_data,
    }
}

pub(crate) fn login_detail_listener(user_data: *mut c_void) -> sys::LoginDetailListener {
    sys::LoginDetailListener {
        has_listener: Some(has_listener),
        on_connect_status: Some(on_connect_status),
        on_disconnected: Some(on_disconnected),
        on_connect_failed: Some(on_connect_failed),
        on_data_sync: Some(on_data_sync),
        on_connect_quality: Some(on_connect_quality),
        release: Some(listener::release_registration_id),
        user_data,
    }
}

unsafe extern "C" fn has_listener(event: i32, user_data: *mut c_void) -> u8 {
    let registration_id = *user_data.cast::<u64>();
    use sys::auth_event::*;
    let subscribed = match event {
        LOGIN_STATUS => interested(&LOGIN, registration_id, |l| l.on_login_status.is_some()),
        LOGIN_FAILED => interested(&LOGIN, registration_id, |l| l.on_login_failed.is_some()),
        KICKED_OFFLINE => interested(&LOGIN, registration_id, |l| l.on_kicked_offline.is_some()),
        LOGIN_CLIENT_CHANGED => interested(&LOGIN, registration_id, |l| {
            l.on_login_client_changed.is_some()
        }),
        CONNECT_STATUS => interested(&DETAIL, registration_id, |l| l.on_connect_status.is_some()),
        DISCONNECTED => interested(&DETAIL, registration_id, |l| l.on_disconnected.is_some()),
        CONNECT_FAILED => interested(&DETAIL, registration_id, |l| l.on_connect_failed.is_some()),
        DATA_SYNC => interested(&DETAIL, registration_id, |l| l.on_data_sync.is_some()),
        CONNECT_QUALITY => interested(&DETAIL, registration_id, |l| l.on_connect_quality.is_some()),
        _ => false,
    };
    subscribed as u8
}

unsafe extern "C" fn on_login_status(status: i32, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    dispatch(&LOGIN, registration_id, |listener| {
        if let Some(f) = &listener.on_login_status {
            f(status.into());
        }
    });
}

unsafe extern "C" fn on_login_failed(error: &sys::Error, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    dispatch(&LOGIN, registration_id, |listener| {
        if let Some(f) = &listener.on_login_failed {
            f(&unsafe { error_from(error) });
        }
    });
}

unsafe extern "C" fn on_kicked_offline(detail: &sys::KickedOfflineDetail, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    dispatch(&LOGIN, registration_id, |listener| {
        if let Some(f) = &listener.on_kicked_offline {
            f(&unsafe { kicked_from(detail) });
        }
    });
}

unsafe extern "C" fn on_login_client_changed(
    change: i32,
    data: *const sys::LoginClient,
    len: usize,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let clients = std::cell::OnceCell::<Vec<LoginClient>>::new();
    dispatch(&LOGIN, registration_id, |listener| {
        if let Some(f) = &listener.on_login_client_changed {
            f(
                change.into(),
                clients.get_or_init(|| {
                    unsafe { slice(data, len) }
                        .iter()
                        .map(|c| unsafe { client_from(c) })
                        .collect()
                }),
            );
        }
    });
}

unsafe extern "C" fn on_connect_status(status: i32, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    dispatch(&DETAIL, registration_id, |listener| {
        if let Some(f) = &listener.on_connect_status {
            f(status.into());
        }
    });
}

unsafe extern "C" fn on_disconnected(error: Option<&sys::Error>, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    dispatch(&DETAIL, registration_id, |listener| {
        if let Some(f) = &listener.on_disconnected {
            f(error.map(|e| unsafe { error_from(e) }).as_ref());
        }
    });
}

unsafe extern "C" fn on_connect_failed(error: &sys::Error, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    dispatch(&DETAIL, registration_id, |listener| {
        if let Some(f) = &listener.on_connect_failed {
            f(&unsafe { error_from(error) });
        }
    });
}

unsafe extern "C" fn on_data_sync(
    kind: i32,
    state: i32,
    error: Option<&sys::Error>,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    dispatch(&DETAIL, registration_id, |listener| {
        if let Some(f) = &listener.on_data_sync {
            f(
                kind.into(),
                state.into(),
                error.map(|e| unsafe { error_from(e) }).as_ref(),
            );
        }
    });
}

unsafe extern "C" fn on_connect_quality(info: &sys::ConnectQualityInfo, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    dispatch(&DETAIL, registration_id, |listener| {
        if let Some(f) = &listener.on_connect_quality {
            f(&ConnectQualityInfo {
                state: info.state.into(),
                reason: info.reason.into(),
                probe_count: info.probe_count,
                timeout: info.timeout,
            });
        }
    });
}

fn clear<T>(table: &Subscribers<T>) {
    let removed = std::mem::take(&mut *table.entries.lock().unwrap());
    // SDK shutdown already detached the listener. Only release the handle.
    let native = table.native.lock().unwrap().take();
    drop(native);
    // Isolate each destructor: it may panic or call the SDK while uninit holds the lifecycle lock.
    for (_, listener) in removed.into_values() {
        callback(|| drop(listener));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    #[ignore = "requires the native NIM SDK on the library search path"]
    fn queued_status_notifications_cannot_roll_back_or_cross_clients() -> Result<()> {
        use futures_util::{FutureExt, StreamExt};
        let dir = std::env::temp_dir().join(format!("nim-watch-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let config = InitOption {
            app_key: "offline-test".into(),
            app_data_path: dir.to_string_lossy().into_owned(),
            ..Default::default()
        };
        Client::init(config.clone())?;
        let mut old = LoginService.watch_status()?;
        // Keep the listener alive just like a dispatch already in progress.
        let in_flight = LOGIN
            .entries
            .lock()
            .unwrap()
            .values()
            .find(|(_, listener)| listener.watch_id.is_some())
            .map(|(_, listener)| Arc::clone(listener))
            .unwrap();
        let delayed = in_flight.on_login_status.as_ref().unwrap();
        delayed(LoginStatus::LoggingIn);
        assert!(matches!(
            old.next().now_or_never(),
            Some(Some(Ok(LoginStatus::LoggedOut)))
        ));
        delayed(LoginStatus::LoggingIn);
        assert!(old.next().now_or_never().is_none());
        Client::uninit()?;

        Client::init(config)?;
        let mut new = LoginService.watch_status()?;
        delayed(LoginStatus::LoggedIn);
        assert_eq!(old.current()?, None);
        assert!(matches!(old.next().now_or_never(), Some(None)));
        assert!(matches!(
            new.next().now_or_never(),
            Some(Some(Ok(LoginStatus::LoggedOut)))
        ));
        Client::uninit()?;
        std::fs::remove_dir_all(dir).unwrap();
        Ok(())
    }

    #[test]
    fn native_listener_tracks_first_and_last_subscriber() {
        static TABLE: Subscribers<()> = Subscribers::new();
        static CHANGES: Mutex<Vec<u8>> = Mutex::new(Vec::new());
        let watch = || {
            subscribe_with(&TABLE, &Arc::new(()), |_| {
                CHANGES.lock().unwrap().push(1);
                Ok(Box::new(|| CHANGES.lock().unwrap().push(0)))
            })
            .unwrap()
        };
        let first = watch();
        let second = watch();
        first.unsubscribe();
        assert_eq!(*CHANGES.lock().unwrap(), [1]);
        drop(second);
        drop(watch());
        assert_eq!(*CHANGES.lock().unwrap(), [1, 0, 1, 0]);
    }

    #[test]
    fn late_event_cannot_reach_a_new_registration_on_the_same_client() {
        static TABLE: Subscribers<()> = Subscribers::new();
        let watch = || subscribe_with(&TABLE, &Arc::new(()), |_| Ok(Box::new(|| {}))).unwrap();
        let first = watch();
        let old = TABLE.entries.lock().unwrap().values().next().unwrap().0;
        drop(first);
        let _new = watch();
        assert!(!interested(&TABLE, old, |_| true));
    }

    #[test]
    fn deferred_removal_does_not_detach_a_new_subscription() {
        static TABLE: Subscribers<()> = Subscribers::new();
        static REMOVALS: AtomicU64 = AtomicU64::new(0);
        let watch = || {
            subscribe_with(&TABLE, &Arc::new(()), |_| {
                Ok(Box::new(|| {
                    REMOVALS.fetch_add(1, Ordering::Relaxed);
                }))
            })
            .unwrap()
        };
        let first = watch();
        let worker = native_callback::cleanup_sender().unwrap();
        let (resume, wait) = mpsc::channel();
        let (done, finished) = mpsc::channel();
        worker.send(Box::new(move || wait.recv().unwrap())).unwrap();
        callback(|| drop(first));
        assert!(TABLE.entries.lock().unwrap().is_empty());
        let second = watch();
        worker
            .send(Box::new(move || done.send(()).unwrap()))
            .unwrap();
        resume.send(()).unwrap();
        finished
            .recv_timeout(std::time::Duration::from_secs(3))
            .unwrap();
        assert_eq!(REMOVALS.load(Ordering::Relaxed), 0);
        drop(second);
        assert_eq!(REMOVALS.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn failed_native_registration_leaves_no_subscriber() {
        static TABLE: Subscribers<()> = Subscribers::new();
        assert!(subscribe_with(&TABLE, &Arc::new(()), |_| Err(Error::new(
            ErrorCode::Internal,
            "failed"
        )))
        .is_err());
        assert!(TABLE.entries.lock().unwrap().is_empty());
    }

    #[test]
    fn invalid_handle_destination_releases_listener_context_once() {
        unsafe extern "C" fn release(data: *mut c_void) {
            (*data.cast::<AtomicU64>()).fetch_add(1, Ordering::Relaxed);
        }
        let mut count = AtomicU64::new(0);
        let callbacks = sys::LoginListener {
            release: Some(release),
            ..login_listener(ptr(&mut count))
        };
        let result =
            unsafe { sys::nim_auth_service_add_login_listener(&callbacks, std::ptr::null_mut()) };
        assert_eq!(result.code, 191004);
        assert_eq!(count.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn shutdown_releases_native_handle_without_calling_remove() {
        static TABLE: Subscribers<()> = Subscribers::new();
        let (tx, rx) = mpsc::channel();
        let guard = subscribe_with(&TABLE, &Arc::new(()), |_| {
            Ok(Box::new(move || tx.send(()).unwrap()))
        })
        .unwrap();
        clear(&TABLE);
        assert_eq!(rx.try_recv(), Err(mpsc::TryRecvError::Disconnected));
        drop(guard);
    }

    #[test]
    fn guards_clean_up_once_on_explicit_release_or_drop() {
        let (tx, rx) = mpsc::channel();
        let listen = || {
            let tx = tx.clone();
            Subscription::new(move || tx.send("listener").unwrap())
        };
        let register = || {
            let tx = tx.clone();
            Registration::new(move || tx.send("parser").unwrap())
        };
        listen().unsubscribe();
        drop(listen());
        register().unregister();
        drop(register());
        assert_eq!(
            rx.try_iter().collect::<Vec<_>>(),
            ["listener", "listener", "parser", "parser"]
        );
    }

    #[test]
    fn dropping_a_subscription_releases_its_captures_outside_the_table_lock() {
        static TABLE: Subscribers<Mutex<Subscription>> = Subscribers::new();
        let (tx, rx) = mpsc::channel();
        let inner = Subscription::new(move || tx.send(TABLE.entries.try_lock().is_ok()).unwrap());
        drop(subscribe(&TABLE, next_id(), Mutex::new(inner)));
        assert!(rx.try_recv().unwrap());
    }

    #[test]
    fn panicking_capture_does_not_interrupt_listener_cleanup() {
        static FIRST: Subscribers<Mutex<Subscription>> = Subscribers::new();
        static SECOND: Subscribers<Mutex<Subscription>> = Subscribers::new();
        let (tx, rx) = mpsc::channel();
        let bad = Subscription::new(|| panic!("capture failed to drop"));
        let same_table = tx.clone();
        let next = Subscription::new(move || same_table.send(IN_CALLBACK.get()).unwrap());
        let good = Subscription::new(move || tx.send(IN_CALLBACK.get()).unwrap());
        let _first = subscribe(&FIRST, next_id(), Mutex::new(bad));
        let _next = subscribe(&FIRST, next_id(), Mutex::new(next));
        let _second = subscribe(&SECOND, next_id(), Mutex::new(good));

        clear(&FIRST);
        assert!(rx.try_recv().unwrap());
        clear(&SECOND);

        assert!(rx.try_recv().unwrap());
        assert!(!IN_CALLBACK.get());
    }

    #[test]
    fn client_change_copies_borrowed_fields_and_rejects_blocking_reentry() {
        let registration_id = next_id();
        let (tx, rx) = mpsc::channel();
        let listener = LoginListener {
            on_login_client_changed: Some(Box::new(move |change, clients| {
                let service = LoginService;
                let error = futures_executor::block_on(service.logout()).unwrap_err();
                tx.send((change, clients[0].clone(), error.code)).unwrap();
            })),
            ..Default::default()
        };
        let guard = subscribe(&LOGIN, registration_id, listener);
        let user = sys::LoginClient {
            r#type: 64,
            os: "macOS".into(),
            timestamp: u64::MAX,
            custom_tag: "Alex\u{2019}s device".into(),
            custom_client_type: 0,
            client_id: "client".into(),
            client_ip: "".into(),
        };
        unsafe {
            on_login_client_changed(
                2,
                &user,
                1,
                std::ptr::from_ref(&registration_id).cast_mut().cast(),
            );
        }
        guard.unsubscribe();
        let (change, client, code) = rx.try_recv().unwrap();
        assert_eq!(change, LoginClientChange::Login);
        assert_eq!(client.r#type, LoginClientType::MacOs);
        assert_eq!(client.custom_tag, "Alex\u{2019}s device");
        assert_eq!(client.timestamp, u64::MAX);
        assert_eq!(code, 190002);
    }

    #[test]
    fn delayed_events_are_ignored_and_a_listener_can_unsubscribe_during_dispatch() {
        let (tx, rx) = mpsc::channel();
        let slot = Arc::new(Mutex::new(None::<Subscription>));
        let owner = Arc::clone(&slot);
        let registration_id = next_id();
        let listener = LoginListener {
            on_login_status: Some(Box::new(move |status| {
                owner.lock().unwrap().take().unwrap().unsubscribe();
                tx.send(status).unwrap();
            })),
            ..Default::default()
        };
        *slot.lock().unwrap() = Some(subscribe(&LOGIN, registration_id, listener));
        let wants = |registration_id: u64, event| unsafe {
            has_listener(
                event,
                std::ptr::from_ref(&registration_id).cast_mut().cast(),
            )
        };
        let event = sys::auth_event::LOGIN_STATUS;
        assert_eq!(wants(registration_id, event), 1);
        assert_eq!(wants(next_id(), event), 0);
        unsafe {
            on_login_status(
                1,
                std::ptr::from_ref(&(registration_id.wrapping_sub(1)))
                    .cast_mut()
                    .cast(),
            );
        }
        unsafe {
            on_login_status(2, std::ptr::from_ref(&registration_id).cast_mut().cast());
        }
        assert_eq!(wants(registration_id, event), 0);
        unsafe {
            on_login_status(0, std::ptr::from_ref(&registration_id).cast_mut().cast());
        }
        assert_eq!(rx.try_recv().unwrap(), LoginStatus::from(2));
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn quality_event_preserves_unknown_state_and_probe_details() {
        let (tx, rx) = mpsc::channel();
        let registration_id = next_id();
        let listener = LoginDetailListener {
            on_connect_quality: Some(Box::new(move |info| {
                tx.send((info.state, info.reason, info.probe_count, info.timeout))
                    .unwrap();
            })),
            ..Default::default()
        };
        let guard = subscribe(&DETAIL, registration_id, listener);
        let wants = |registration_id: u64, event| unsafe {
            has_listener(
                event,
                std::ptr::from_ref(&registration_id).cast_mut().cast(),
            )
        };
        assert_eq!(wants(registration_id, sys::auth_event::CONNECT_QUALITY), 1);
        assert_eq!(wants(registration_id, sys::auth_event::LOGIN_STATUS), 0);
        unsafe {
            on_connect_quality(
                &sys::ConnectQualityInfo {
                    state: 999,
                    reason: 5,
                    probe_count: 2,
                    timeout: 3000,
                },
                std::ptr::from_ref(&registration_id).cast_mut().cast(),
            );
        }
        drop(guard);
        assert_eq!(
            rx.try_recv().unwrap(),
            (
                ConnectQuality::from(999),
                ConnectQualityReason::from(5),
                2,
                3000
            )
        );
    }
}
