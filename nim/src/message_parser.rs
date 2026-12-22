use crate::*;

impl MessageService {
    /// 注册 IM 自定义消息附件解析器 `parser`，保留返回的 [`Registration`] 以持续解析。
    /// 调用 [`Registration::unregister`] 或丢弃注册后不再启动新的解析，已开始的解析可继续执行。
    /// 最新注册的解析器最先尝试，首个返回有效结果的解析器生效。全部跳过时由 SDK 保留原始附件。
    /// 客户端未初始化时返回 191001，在 SDK 回调内遇忙时返回 190002。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::MessageService;
    ///
    /// fn install(service: &MessageService) -> nim::Result<nim::Registration> {
    ///     service.register_custom_attachment_parser(Box::new(|raw, sub_type| {
    ///         (sub_type == 7).then(|| raw.trim().to_owned())
    ///     }))
    /// }
    /// ```
    pub fn register_custom_attachment_parser(
        &self,
        parser: MessageCustomAttachmentParser,
    ) -> Result<Registration> {
        let cleanup = with_service(|| {
            native_callback::attach(parser, move |context| {
                let mut raw = std::ptr::null_mut();
                check(unsafe {
                    sys::nim_message_service_register_custom_attachment_parser(
                        Some(parse_attachment),
                        Some(release_parser),
                        &mut raw,
                        context,
                    )
                })?;
                let handle = unsafe {
                    native_callback::Handle::new(
                        raw,
                        sys::nim_message_service_release_custom_attachment_parser,
                    )?
                };
                Ok(move || {
                    let _ = with_service(|| {
                        check(unsafe {
                            sys::nim_message_service_unregister_custom_attachment_parser(
                                handle.as_ptr(),
                            )
                        })
                    });
                })
            })
        })?;
        Ok(Registration::new(cleanup))
    }

    /// 设置唯一的 IM 消息过滤器 `filter`。建议在登录前安装。传入 `None` 恢复接收所有消息。
    /// 替换或清除不会中断已经开始的回调。客户端未初始化或在 SDK 回调中遇忙时返回错误。
    /// 原生 SDK 自 10.8.30 支持。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// fn mute(service: &nim::MessageService, account: String) -> nim::Result<()> {
    ///     service.set_message_filter(Some(Box::new(move |message| message.sender_id == account)))
    /// }
    /// ```
    pub fn set_message_filter(&self, filter: Option<MessageFilter>) -> Result<()> {
        with_service(|| {
            check(unsafe {
                match filter {
                    Some(filter) => sys::nim_message_service_set_message_filter(
                        Some(should_ignore),
                        Some(release_filter),
                        Box::into_raw(Box::new(filter)).cast(),
                    ),
                    None => sys::nim_message_service_set_message_filter(
                        None,
                        None,
                        std::ptr::null_mut(),
                    ),
                }
            })
        })
    }
}

impl ChatroomService {
    /// 为当前聊天室实例注册附件解析器 `parser`，保留返回的 [`Registration`] 以持续解析。
    /// 调用 [`Registration::unregister`] 或丢弃注册后不再启动新的解析，已开始的解析可继续执行。
    /// 后注册的先执行，首个返回有效结果的解析器生效。全部跳过时保留原始附件。
    /// 实例已销毁时返回 191001，在 SDK 回调中遇忙时返回 190002。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// fn install(room: &nim::ChatroomService) -> nim::Result<nim::Registration> {
    ///     room.register_custom_attachment_parser(Box::new(|raw, sub_type| {
    ///         (sub_type == 9).then(|| raw.trim().to_owned())
    ///     }))
    /// }
    /// ```
    pub fn register_custom_attachment_parser(
        &self,
        parser: ChatroomMessageCustomAttachmentParser,
    ) -> Result<Registration> {
        let cleanup = unsafe {
            chatroom_dispatch::register(
                self.0,
                parser,
                |id, context, handle| {
                    sys::nim_chatroom_service_register_custom_attachment_parser(
                        id,
                        Some(parse_attachment),
                        Some(release_parser),
                        handle,
                        context,
                    )
                },
                sys::nim_chatroom_service_unregister_custom_attachment_parser,
                sys::nim_chatroom_service_release_custom_attachment_parser,
            )?
        };
        Ok(Registration::new(cleanup))
    }
}

unsafe extern "C" fn parse_attachment(
    attach: sys::StringView,
    sub_type: i32,
    result: *mut sys::MessageParserResult,
    context: *mut c_void,
) {
    native_callback::dispatch(context, |parser: &MessageCustomAttachmentParser| {
        let raw = String::from_utf8_lossy(slice(attach.data, attach.len));
        if let Some(value) = parser(&raw, sub_type) {
            sys::nim_message_service_set_parser_result(result, value.as_str().into());
        }
    });
}

unsafe extern "C" fn release_parser(context: *mut c_void) {
    native_callback::release::<MessageCustomAttachmentParser>(context);
}

unsafe extern "C" fn should_ignore(message: *const sys::Message, context: *mut c_void) -> u8 {
    let mut ignore = false;
    callback(|| {
        let filter = &*context.cast::<MessageFilter>();
        ignore = filter(&Message::from_raw(&*message));
    });
    u8::from(ignore)
}

unsafe extern "C" fn release_filter(context: *mut c_void) {
    callback(|| drop(Box::from_raw(context.cast::<MessageFilter>())));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn failed_parser_registration_releases_user_data_once() {
        unsafe extern "C" fn count_release(context: *mut c_void) {
            *context.cast::<usize>() += 1;
        }

        let mut releases = 0usize;
        let mut handle = std::ptr::null_mut();
        let error = unsafe {
            sys::nim_message_service_register_custom_attachment_parser(
                None,
                Some(count_release),
                &mut handle,
                ptr(&mut releases),
            )
        };
        assert_eq!(error.code, ErrorCode::InvalidParameter as u32);
        assert!(handle.is_null());
        assert_eq!(releases, 1);
    }

    #[test]
    fn parser_is_retained_until_the_native_owner_releases_it() {
        let marker = Arc::new(());
        let weak = Arc::downgrade(&marker);
        let (tx, rx) = std::sync::mpsc::channel();
        let parser: MessageCustomAttachmentParser = Box::new(move |raw, subtype| {
            let _keep = &marker;
            tx.send((raw.to_owned(), subtype, IN_CALLBACK.get()))
                .unwrap();
            None
        });
        let mut context = std::ptr::null_mut();
        let cleanup = native_callback::attach(parser, |raw| {
            context = raw;
            Ok(|| {})
        })
        .unwrap();
        assert_eq!(weak.strong_count(), 1);
        unsafe {
            parse_attachment("raw".into(), 7, std::ptr::null_mut(), context);
            assert_eq!(rx.try_recv().unwrap(), ("raw".to_owned(), 7, true));
            assert!(!IN_CALLBACK.get());
            release_parser(context);
        }
        assert_eq!(weak.strong_count(), 0);
        drop(Registration::new(cleanup));
    }

    #[test]
    fn parser_can_unregister_during_dispatch_and_skip_late_calls() {
        let registration = Arc::new(Mutex::new(None::<Registration>));
        let current = registration.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        let parser: MessageCustomAttachmentParser = Box::new(move |_, _| {
            tx.send(()).unwrap();
            if let Some(token) = current.lock().unwrap().take() {
                token.unregister();
            }
            None
        });
        let mut context = std::ptr::null_mut();
        let (done, cleaned) = std::sync::mpsc::channel();
        let cleanup = native_callback::attach(parser, |raw| {
            context = raw;
            Ok(move || {
                done.send(IN_CALLBACK.get()).unwrap();
            })
        })
        .unwrap();
        *registration.lock().unwrap() = Some(Registration::new(cleanup));
        unsafe {
            for _ in 0..2 {
                parse_attachment("raw".into(), 7, std::ptr::null_mut(), context);
            }
            release_parser(context);
        }
        assert_eq!(rx.try_iter().count(), 1);
        assert!(!cleaned
            .recv_timeout(std::time::Duration::from_secs(3))
            .unwrap());
    }

    #[test]
    fn filter_reads_owned_message_fields_and_keeps_messages_on_panic() {
        let inputs = Inputs::default();
        let message = Message {
            sender_id: "muted".into(),
            ..Default::default()
        };
        let raw = message.to_raw(&inputs);
        let check = |filter: MessageFilter| unsafe {
            let context = Box::into_raw(Box::new(filter)).cast();
            let ignored = should_ignore(&raw, context);
            release_filter(context);
            ignored
        };
        assert_eq!(check(Box::new(|m| m.sender_id == "muted")), 1);
        assert_eq!(check(Box::new(|_| panic!("filter failed"))), 0);
        assert!(!IN_CALLBACK.get());
    }

    #[test]
    fn uninitialized_clients_reject_parsers_before_transferring_ownership() {
        let marker = Arc::new(());
        let weak = Arc::downgrade(&marker);
        let parser = Box::new(move |_: &str, _: i32| {
            let _keep = &marker;
            None
        });
        let error = MessageService
            .register_custom_attachment_parser(parser)
            .unwrap_err();
        assert_eq!(error.code, 191001);
        assert_eq!(weak.strong_count(), 0);
        assert!(ChatroomService(0)
            .register_custom_attachment_parser(Box::new(|_, _| None))
            .is_err());
    }
}
