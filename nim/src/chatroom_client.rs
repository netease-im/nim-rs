use crate::*;

// The SDK owns the instance list. Serialize native access with instance destruction and shutdown.
static INITIALIZED: Mutex<bool> = Mutex::new(false);

fn lifecycle() -> Result<MutexGuard<'static, bool>> {
    if IN_CALLBACK.get() {
        return INITIALIZED
            .try_lock()
            .map_err(|_| Error::new(ErrorCode::IllegalState, "chatroom busy during callback"));
    }
    Ok(INITIALIZED.lock().unwrap())
}

pub(crate) fn initialized() -> Result<MutexGuard<'static, bool>> {
    let state = lifecycle()?;
    if !*state {
        return Err(Error::new(ErrorCode::Misuse, "chatroom not initialized"));
    }
    Ok(state)
}

fn exists(id: u32) -> Result<bool> {
    let mut found = 0;
    check(unsafe { sys::nim_chatroom_client_get_instance(id, &mut found) })?;
    Ok(found != 0)
}

pub(crate) fn with_instance<T>(id: u32, f: impl FnOnce() -> Result<T>) -> Result<T> {
    let _guard = initialized()?;
    if !exists(id)? {
        return Err(Error::new(ErrorCode::Misuse, "chatroom instance expired"));
    }
    f()
}

fn ensure_outside_callback() -> Result<()> {
    if IN_CALLBACK.get() {
        return Err(Error::new(
            ErrorCode::Misuse,
            "cannot destroy chatroom in SDK callback",
        ));
    }
    Ok(())
}

impl ChatroomClient {
    /// 同步加载聊天室 SDK，用 `option` 初始化进程级环境。创建任意实例前调用一次。
    /// 空 App Key 或无效路径返回 191004，重复初始化返回 191001，加载失败返回 190001。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::{ChatroomClient, InitOption};
    ///
    /// fn start(app_key: String, directory: String) -> nim::Result<()> {
    ///     ChatroomClient::init(InitOption {
    ///         app_key, app_data_path: directory, ..Default::default()
    ///     })
    /// }
    /// ```
    pub fn init(option: InitOption) -> Result<()> {
        let mut state = lifecycle()?;
        if *state {
            return Err(Error::new(
                ErrorCode::Misuse,
                "chatroom already initialized",
            ));
        }
        option.with_raw(|raw| check(unsafe { sys::nim_chatroom_client_init(raw) }))?;
        *state = true;
        Ok(())
    }

    /// 退出并销毁所有实例，释放聊天室 SDK 资源。程序退出前从非 SDK 回调线程调用。
    /// 尚未初始化或在 SDK 回调内调用时返回 191001。释放期间可能阻塞。
    /// 所有实例的服务和订阅失效，未完成请求被取消，已开始的回调可继续至返回。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// fn shutdown() -> nim::Result<()> {
    ///     nim::ChatroomClient::uninit()
    /// }
    /// ```
    pub fn uninit() -> Result<()> {
        Self::close_all(true)
    }

    /// 创建独立的聊天室实例。未初始化返回 191001，原生实例创建失败返回 190001。
    /// 在 SDK 回调内遇到其他操作正占用客户端时返回 190002。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// fn create() -> nim::Result<nim::ChatroomClient> {
    ///     nim::ChatroomClient::new_instance()
    /// }
    /// ```
    pub fn new_instance() -> Result<Self> {
        let _guard = initialized()?;
        let mut id = 0;
        check(unsafe { sys::nim_chatroom_client_new_instance(&mut id) })?;
        Ok(Self(id))
    }

    /// 退出并销毁当前生命周期中 ID 为 `instance_id` 的实例，取消其请求及订阅。
    /// 不影响其他实例。不存在时返回成功。未初始化或在 SDK 回调中调用时返回 191001。
    /// 此操作可能阻塞，已经开始的回调可继续至返回。请勿跨初始化周期使用旧 ID。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::ChatroomClient;
    ///
    /// fn close(client: ChatroomClient) -> nim::Result<()> {
    ///     ChatroomClient::destroy_instance(client.get_instance_id())
    /// }
    /// ```
    pub fn destroy_instance(instance_id: u32) -> Result<()> {
        ensure_outside_callback()?;
        let state = initialized()?;
        check(unsafe { sys::nim_chatroom_client_destroy_instance(instance_id) })?;
        let subscriptions = chatroom_dispatch::detach(Some(instance_id));
        drop(state);
        drop(subscriptions);
        Ok(())
    }

    /// 按 `instance_id` 查询现有实例，未找到时返回 `Ok(None)`。
    /// 未初始化返回 191001，SDK 回调中客户端正忙返回 190002。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::ChatroomClient;
    ///
    /// fn find(id: u32) -> nim::Result<Option<ChatroomClient>> {
    ///     ChatroomClient::get_instance(id)
    /// }
    /// ```
    pub fn get_instance(instance_id: u32) -> Result<Option<Self>> {
        let _guard = initialized()?;
        Ok(exists(instance_id)?.then_some(Self(instance_id)))
    }

    /// 获取当前所有实例的快照。没有实例时返回空列表，顺序未指定。
    /// 未初始化返回 191001，SDK 回调中客户端正忙返回 190002。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// fn count() -> nim::Result<usize> {
    ///     Ok(nim::ChatroomClient::get_instance_list()?.len())
    /// }
    /// ```
    pub fn get_instance_list() -> Result<Vec<Self>> {
        let _guard = initialized()?;
        let mut ids = Vec::<u32>::new();
        check(unsafe {
            sys::nim_chatroom_client_get_instance_list(Some(on_instance), ptr(&mut ids))
        })?;
        Ok(ids.into_iter().map(Self).collect())
    }

    /// 同步退出并销毁所有实例，保留初始化状态，可再次创建实例。
    /// 此操作可能阻塞，取消所有实例的请求和订阅，已开始的回调可继续至返回。
    /// 未初始化或在 SDK 回调内调用时返回 191001。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// fn leave_all() -> nim::Result<()> {
    ///     nim::ChatroomClient::destroy_all()
    /// }
    /// ```
    pub fn destroy_all() -> Result<()> {
        Self::close_all(false)
    }

    fn close_all(shutdown: bool) -> Result<()> {
        ensure_outside_callback()?;
        let mut state = initialized()?;
        check(unsafe {
            if shutdown {
                sys::nim_chatroom_client_uninit()
            } else {
                sys::nim_chatroom_client_destroy_all()
            }
        })?;
        if shutdown {
            *state = false;
        }
        let subscriptions = chatroom_dispatch::detach(None);
        drop(state);
        drop(subscriptions);
        Ok(())
    }

    /// 返回创建时分配的原生实例 ID，包括 0。读取 ID 不验证句柄是否仍有效。
    /// 重新初始化后 ID 可复用，销毁前请停止使用与该 ID 相关的所有句柄。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// fn instance_id(client: &nim::ChatroomClient) -> u32 {
    ///     client.get_instance_id()
    /// }
    /// ```
    pub fn get_instance_id(&self) -> u32 {
        self.0
    }

    /// 获取与当前实例绑定的聊天室服务。实例不存在返回 191001，回调中客户端正忙返回 190002。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// fn room(client: &nim::ChatroomClient) -> nim::Result<nim::ChatroomService> {
    ///     client.chatroom_service()
    /// }
    /// ```
    pub fn chatroom_service(&self) -> Result<ChatroomService> {
        with_instance(self.0, || Ok(ChatroomService(self.0)))
    }

    /// 获取与当前实例绑定的队列服务。实例不存在返回 191001，回调中客户端正忙返回 190002。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// fn queue(client: &nim::ChatroomClient) -> nim::Result<nim::ChatroomQueueService> {
    ///     client.chatroom_queue_service()
    /// }
    /// ```
    pub fn chatroom_queue_service(&self) -> Result<ChatroomQueueService> {
        with_instance(self.0, || Ok(ChatroomQueueService(self.0)))
    }

    /// 获取当前聊天室实例的存储服务。实例不存在返回 191001，回调中客户端正忙返回 190002。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// fn files(client: &nim::ChatroomClient) -> nim::Result<nim::StorageService> {
    ///     client.storage_service()
    /// }
    /// ```
    pub fn storage_service(&self) -> Result<StorageService> {
        with_instance(self.0, || Ok(StorageService(Some(self.0))))
    }
}

unsafe extern "C" fn on_instance(id: u32, result: *mut c_void) {
    (*result.cast::<Vec<u32>>()).push(id);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_output_is_rejected_before_accessing_the_sdk() {
        let error = unsafe { sys::nim_chatroom_client_new_instance(std::ptr::null_mut()) };
        assert_eq!(error.code, ErrorCode::InvalidParameter as u32);
        let error =
            unsafe { sys::nim_chatroom_client_get_instance_list(None, std::ptr::null_mut()) };
        assert_eq!(error.code, ErrorCode::InvalidParameter as u32);
    }

    #[test]
    fn callback_cannot_destroy_instances_or_shutdown() {
        let previous = IN_CALLBACK.replace(true);
        let results = [
            ChatroomClient::destroy_instance(0),
            ChatroomClient::destroy_all(),
            ChatroomClient::uninit(),
        ];
        IN_CALLBACK.set(previous);
        for result in results {
            assert_eq!(result.unwrap_err().code, ErrorCode::Misuse as u32);
        }
    }

    fn check_pending_enter(first: ChatroomClient, second: ChatroomClient) {
        use futures_executor::block_on;
        use std::future::Future;
        use std::sync::{mpsc, Arc};
        use std::task::{Context, Poll, Waker};
        use std::time::Duration;

        let (started, ready) = mpsc::channel();
        let (release, wait) = mpsc::channel();
        let wait = Mutex::new(wait);
        let timeout = Duration::from_secs(5);
        let params = ChatroomEnterParams {
            account_id: "first".into(),
            anonymous_mode: true,
            link_provider: Some(Arc::new(move |_, account| {
                let _ = started.send(account.to_owned());
                let _ = wait.lock().unwrap().recv_timeout(timeout);
                Vec::new()
            })),
            ..Default::default()
        };
        let mut cx = Context::from_waker(Waker::noop());
        let mut request = Box::pin(first.enter("42", &params));
        assert!(request.as_mut().poll(&mut cx).is_pending());
        assert_eq!(ready.recv_timeout(timeout).unwrap(), "first");
        drop(request);

        // Queue another provider while the first is still running.
        let (sent, received) = mpsc::channel();
        let next = ChatroomEnterParams {
            account_id: "second".into(),
            anonymous_mode: true,
            link_provider: Some(Arc::new(move |_, account| {
                let _ = sent.send(account.to_owned());
                Vec::new()
            })),
            ..Default::default()
        };
        let mut queued = Box::pin(first.enter("44", &next));
        assert!(queued.as_mut().poll(&mut cx).is_pending());
        let invalid = ChatroomEnterParams::default();
        let mut retry = Box::pin(first.enter("43", &invalid));
        let submitted = retry.as_mut().poll(&mut cx);
        let exit = first.exit();
        release.send(()).unwrap();
        assert_eq!(received.recv_timeout(timeout).unwrap(), "second");
        assert_eq!(
            block_on(queued).unwrap_err().code,
            ErrorCode::CallbackFailed as u32
        );
        let result = match submitted {
            Poll::Ready(result) => result,
            Poll::Pending => block_on(retry),
        };
        assert_eq!(result.unwrap_err().code, ErrorCode::InvalidParameter as u32);
        exit.unwrap();
        for (client, room) in [(first, "bad\0room"), (second, "43")] {
            let error = block_on(client.enter(room, &invalid)).unwrap_err();
            assert_eq!(error.code, ErrorCode::InvalidParameter as u32);
        }
    }

    fn check_message_attachments(client: ChatroomClient) {
        use futures_executor::block_on;

        let chat = client.chatroom_service().unwrap();
        let message = ChatroomMessage {
            message_client_id: "pending-upload".into(),
            message_type: MessageType::File,
            ..Default::default()
        };
        // Sending requires an attachment, but cancellation only needs the task identity.
        let send = block_on(chat.send_message(&message, &Default::default(), None));
        assert_eq!(send.unwrap_err().code, ErrorCode::InvalidParameter as u32);
        let cancel = block_on(chat.cancel_message_attachment_upload(&message));
        // The native storage service is unavailable until the room is entered.
        assert_eq!(cancel.unwrap_err().code, ErrorCode::IllegalState as u32);

        // The SDK accepts an encoded location and then checks room membership.
        let location = ChatroomMessage {
            message_type: MessageType::Location,
            attachment: Some(MessageAttachment::Universal(
                r#"{"lat":30.25,"lng":120.15}"#.into(),
            )),
            ..Default::default()
        };
        let send = block_on(chat.send_message(&location, &Default::default(), None));
        assert_eq!(send.unwrap_err().code, ErrorCode::IllegalState as u32);

        // Chatrooms can relay an encoded call but cannot encode its fields.
        for (raw, expected) in [
            ("", ErrorCode::InvalidParameter),
            (r#"{"channelId":"channel"}"#, ErrorCode::IllegalState),
        ] {
            let call = MessageCallAttachment {
                raw: raw.into(),
                channel_id: "channel".into(),
                ..Default::default()
            };
            let message = ChatroomMessage {
                message_type: MessageType::Call,
                attachment: Some(call.into()),
                ..Default::default()
            };
            let send = block_on(chat.send_message(&message, &Default::default(), None));
            assert_eq!(send.unwrap_err().code, expected as u32);
        }
    }

    fn check_listener_lifetimes(client: ChatroomClient) {
        use std::sync::Arc;

        let marker = Arc::new(());
        let session = marker.clone();
        let listener = client
            .subscribe_listener(ChatroomClientListener {
                on_chatroom_entered: Some(Box::new(move || {
                    let _keep = &session;
                })),
                ..Default::default()
            })
            .unwrap();
        let chat = client.chatroom_service().unwrap();
        // Removing one subscription must not remove another on the same service.
        let other = Arc::new(());
        let retained = other.clone();
        let other_events = chat
            .subscribe_listener(ChatroomListener {
                on_send_message: Some(Box::new(move |_| {
                    let _keep = &retained;
                })),
                ..Default::default()
            })
            .unwrap();
        let attachment = marker.clone();
        let parser = chat
            .register_custom_attachment_parser(Box::new(move |_, _| {
                let _keep = &attachment;
                None
            }))
            .unwrap();
        assert_eq!(Arc::strong_count(&marker), 3);
        parser.unregister();
        assert_eq!(Arc::strong_count(&marker), 2);
        let message = marker.clone();
        let events = chat
            .subscribe_listener(ChatroomListener {
                on_send_message: Some(Box::new(move |_| {
                    let _keep = &message;
                })),
                ..Default::default()
            })
            .unwrap();
        let queue = client.chatroom_queue_service().unwrap();
        let element = marker.clone();
        let changes = queue
            .subscribe_listener(ChatroomQueueListener {
                on_chatroom_queue_dropped: Some(Box::new(move || {
                    let _keep = &element;
                })),
                ..Default::default()
            })
            .unwrap();

        assert_eq!(Arc::strong_count(&marker), 4);
        events.unsubscribe();
        assert_eq!(Arc::strong_count(&marker), 3);
        assert_eq!(Arc::strong_count(&other), 2);
        drop(other_events);
        assert_eq!(Arc::strong_count(&other), 1);
        callback(|| {
            let _busy = INITIALIZED.lock().unwrap();
            changes.unsubscribe();
        });
        assert_eq!(Arc::strong_count(&marker), 2);
        drop(listener);
        assert_eq!(Arc::strong_count(&marker), 1);
    }

    fn check_instance_destruction(first: ChatroomClient, second: ChatroomClient) {
        use futures_util::{FutureExt, StreamExt};
        let mut remaining = second.subscribe().unwrap();
        let id = first.get_instance_id();
        ChatroomClient::destroy_instance(id).unwrap();
        assert_eq!(ChatroomClient::get_instance(id).unwrap(), None);
        assert!(first.chatroom_service().is_err());
        assert!(second.chatroom_service().is_ok());

        assert!(remaining.next().now_or_never().is_none());
        ChatroomClient::destroy_all().unwrap();
        assert!(matches!(remaining.next().now_or_never(), Some(None)));
        assert!(ChatroomClient::get_instance_list().unwrap().is_empty());
        assert!(second.storage_service().is_err());
    }

    #[test]
    #[ignore = "requires the native chatroom SDK on the library search path"]
    fn native_instances_are_isolated_by_sdk_id() {
        let directory =
            std::env::temp_dir().join(format!("nim-chatroom-test-{}", std::process::id()));
        std::fs::create_dir(&directory).unwrap();
        let config = || InitOption {
            app_key: "offline-test".into(),
            app_data_path: directory.to_str().unwrap().into(),
            ..Default::default()
        };
        assert!(ChatroomClient::new_instance().is_err());
        ChatroomClient::init(config()).unwrap();
        assert!(ChatroomClient::init(config()).is_err());
        let first = ChatroomClient::new_instance().unwrap();
        // An instance created through C must also be visible through Rust.
        let mut native_id = 0;
        check(unsafe { sys::nim_chatroom_client_new_instance(&mut native_id) }).unwrap();
        let second = ChatroomClient::get_instance(native_id).unwrap().unwrap();
        let id = first.get_instance_id();
        assert_ne!(id, second.get_instance_id());
        assert_eq!(ChatroomClient::get_instance(id).unwrap(), Some(first));
        let clients = ChatroomClient::get_instance_list().unwrap();
        assert_eq!(clients.len(), 2);
        assert!(clients.contains(&first));
        assert!(clients.contains(&second));
        assert!(first.chatroom_service().is_ok());
        assert!(first.chatroom_queue_service().is_ok());
        assert!(first.storage_service().is_ok());
        check_message_attachments(first);
        check_listener_lifetimes(first);
        check_pending_enter(first, second);
        use futures_util::{FutureExt, StreamExt};
        let mut stale = first.subscribe().unwrap();
        let mut messages = first.chatroom_service().unwrap().subscribe().unwrap();
        let mut queue = first.chatroom_queue_service().unwrap().subscribe().unwrap();
        let parser = first
            .chatroom_service()
            .unwrap()
            .register_custom_attachment_parser(Box::new(|_, _| None))
            .unwrap();
        check_instance_destruction(first, second);
        assert!(matches!(stale.next().now_or_never(), Some(None)));
        assert!(matches!(messages.next().now_or_never(), Some(None)));
        assert!(matches!(queue.next().now_or_never(), Some(None)));
        ChatroomClient::uninit().unwrap();
        ChatroomClient::init(config()).unwrap();
        let third = ChatroomClient::new_instance().unwrap();
        assert_eq!(
            ChatroomClient::get_instance(third.get_instance_id()).unwrap(),
            Some(third)
        );
        let mut current = third.subscribe().unwrap();
        drop(stale);
        drop(parser);
        assert!(current.next().now_or_never().is_none());
        assert!(third.chatroom_queue_service().is_ok());
        ChatroomClient::uninit().unwrap();
        assert!(matches!(current.next().now_or_never(), Some(None)));
        assert!(third.chatroom_service().is_err());
        std::fs::remove_dir_all(directory).unwrap();
    }
}
