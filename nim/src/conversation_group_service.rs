use crate::*;
use listener::{dispatch, Subscribers};
pub(crate) static LISTENERS: Subscribers<ConversationGroupListener> = Subscribers::new();

pub(crate) fn conversation_group_listener(
    user_data: *mut c_void,
) -> sys::ConversationGroupListener {
    sys::ConversationGroupListener {
        has_listener: Some(has_listener),
        on_conversation_group_created: Some(on_conversation_group_created),
        on_conversation_group_deleted: Some(on_conversation_group_deleted),
        on_conversation_group_changed: Some(on_conversation_group_changed),
        on_conversations_added_to_group: Some(on_conversations_added_to_group),
        on_conversations_removed_from_group: Some(on_conversations_removed_from_group),
        release: Some(listener::release_registration_id),
        user_data,
    }
}

unsafe extern "C" fn has_listener(event: i32, user_data: *mut c_void) -> u8 {
    let registration_id = *user_data.cast::<u64>();
    use sys::conversation_group_event::*;
    listener::interested(&LISTENERS, registration_id, |l| match event {
        CONVERSATION_GROUP_CREATED => l.on_conversation_group_created.is_some(),
        CONVERSATION_GROUP_DELETED => l.on_conversation_group_deleted.is_some(),
        CONVERSATION_GROUP_CHANGED => l.on_conversation_group_changed.is_some(),
        CONVERSATIONS_ADDED_TO_GROUP => l.on_conversations_added_to_group.is_some(),
        CONVERSATIONS_REMOVED_FROM_GROUP => l.on_conversations_removed_from_group.is_some(),
        _ => false,
    }) as u8
}

unsafe extern "C" fn on_conversation_group_created(
    conversation_group: sys::ConversationGroup,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let conversation_group: ConversationGroup = ConversationGroup::from_raw(&conversation_group);
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_conversation_group_created {
            f(&conversation_group);
        }
    });
}
unsafe extern "C" fn on_conversation_group_deleted(
    group_id: sys::StringView,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let group_id: String = text(group_id);
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_conversation_group_deleted {
            f(&group_id);
        }
    });
}
unsafe extern "C" fn on_conversation_group_changed(
    conversation_group: sys::ConversationGroup,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let conversation_group: ConversationGroup = ConversationGroup::from_raw(&conversation_group);
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_conversation_group_changed {
            f(&conversation_group);
        }
    });
}
unsafe extern "C" fn on_conversations_added_to_group(
    group_id: sys::StringView,
    conversation_list: sys::ConversationList,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let group_id: String = text(group_id);
    let conversation_list: Vec<Conversation> = slice(conversation_list.data, conversation_list.len)
        .iter()
        .map(|v| Conversation::from_raw(v))
        .collect();
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_conversations_added_to_group {
            f(&group_id, &conversation_list);
        }
    });
}
unsafe extern "C" fn on_conversations_removed_from_group(
    group_id: sys::StringView,
    conversation_ids: sys::StringList,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let group_id: String = text(group_id);
    let conversation_ids: Vec<String> = slice(conversation_ids.data, conversation_ids.len)
        .iter()
        .map(|v| text(*v))
        .collect();
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_conversations_removed_from_group {
            f(&group_id, &conversation_ids);
        }
    });
}
unsafe extern "C" fn receive_conversation_group_result(
    value: *const sys::ConversationGroupResult,
    user_data: *mut c_void,
) {
    request::result(
        user_data,
        value.as_ref(),
        |value| -> ConversationGroupResult { ConversationGroupResult::from_raw(value) },
    );
}
unsafe extern "C" fn receive_conversation_group(
    value: *const sys::ConversationGroup,
    user_data: *mut c_void,
) {
    request::result(user_data, value.as_ref(), |value| -> ConversationGroup {
        ConversationGroup::from_raw(value)
    });
}
unsafe extern "C" fn receive_conversation_group_list(
    value: *const sys::ConversationGroupList,
    user_data: *mut c_void,
) {
    request::result(
        user_data,
        value.as_ref(),
        |value| -> Vec<ConversationGroup> {
            slice(value.data, value.len)
                .iter()
                .map(|v| ConversationGroup::from_raw(v))
                .collect()
        },
    );
}
impl ConversationGroupService {
    /// 订阅 [`ConversationGroupEvent`]。每次调用返回独立的有界事件流，丢弃流即退订。
    /// 客户端未初始化、实例失效或原生注册失败时返回错误。慢消费者处理见 [`EventStream`]。
    ///
    /// ```no_run
    /// use futures_util::StreamExt;
    /// use nim::{ConversationGroupService, ConversationGroupEvent, Result};
    ///
    /// async fn watch(service: &ConversationGroupService, mut handle: impl FnMut(ConversationGroupEvent)) -> Result<()> {
    ///     let mut events = service.subscribe()?;
    ///     while let Some(event) = events.next().await {
    ///         handle(event?);
    ///     }
    ///     Ok(())
    /// }
    /// ```
    pub fn subscribe(&self) -> Result<EventStream<ConversationGroupEvent>> {
        let (tx, stream) = event_stream::channel();
        let subscription = self.subscribe_listener(ConversationGroupListener::events(tx))?;
        Ok(stream.attach(subscription))
    }

    pub(crate) fn subscribe_listener(
        &self,
        listener: ConversationGroupListener,
    ) -> Result<Subscription> {
        unsafe {
            listener::subscribe_native(
                &LISTENERS,
                listener,
                conversation_group_listener,
                sys::nim_conversation_group_service_add_conversation_group_listener,
                sys::nim_conversation_group_service_remove_conversation_group_listener,
                sys::nim_conversation_group_service_release_conversation_group_listener,
            )
        }
    }
    /// 创建会话分组
    /// - `name` 会话分组名称
    /// - `server_extension` 扩展字段
    /// - `conversation_ids` 会话 ID 列表
    ///
    /// 成功时返回 `ConversationGroupResult`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn create_conversation_group(service: &ConversationGroupService, name: &str, server_extension: Option<&str>, conversation_ids: &[String]) -> Result<ConversationGroupResult> {
    ///     service.create_conversation_group(name, server_extension, conversation_ids).await
    /// }
    /// ```
    pub async fn create_conversation_group(
        &self,
        name: &str,
        server_extension: Option<&str>,
        conversation_ids: &[String],
    ) -> Result<ConversationGroupResult> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_conversation_group_service_create_conversation_group(
                name.into(),
                optional_view(server_extension),
                sys::StringList {
                    data: inputs.list(
                        conversation_ids
                            .iter()
                            .map(|item| item.as_str().into())
                            .collect(),
                    ),
                    len: conversation_ids.len(),
                },
                Some(receive_conversation_group_result),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 删除会话分组
    /// - `group_id` 会话分组 ID
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn delete_conversation_group(service: &ConversationGroupService, group_id: &str) -> Result<()> {
    ///     service.delete_conversation_group(group_id).await
    /// }
    /// ```
    pub async fn delete_conversation_group(&self, group_id: &str) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            sys::nim_conversation_group_service_delete_conversation_group(
                group_id.into(),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 更新会话分组
    /// - `group_id` 会话分组 ID
    /// - `name` 新的会话分组名称
    /// - `server_extension` 扩展字段
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn update_conversation_group(service: &ConversationGroupService, group_id: &str, name: Option<&str>, server_extension: Option<&str>) -> Result<()> {
    ///     service.update_conversation_group(group_id, name, server_extension).await
    /// }
    /// ```
    pub async fn update_conversation_group(
        &self,
        group_id: &str,
        name: Option<&str>,
        server_extension: Option<&str>,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            sys::nim_conversation_group_service_update_conversation_group(
                group_id.into(),
                optional_view(name),
                optional_view(server_extension),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 添加会话到会话分组
    /// - `group_id` 会话分组 ID
    /// - `conversation_ids` 会话 ID 列表
    ///
    /// 成功时返回 `Vec<ConversationOperationResult>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn add_conversations_to_group(service: &ConversationGroupService, group_id: &str, conversation_ids: &[String]) -> Result<Vec<ConversationOperationResult>> {
    ///     service.add_conversations_to_group(group_id, conversation_ids).await
    /// }
    /// ```
    pub async fn add_conversations_to_group(
        &self,
        group_id: &str,
        conversation_ids: &[String],
    ) -> Result<Vec<ConversationOperationResult>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_conversation_group_service_add_conversations_to_group(
                group_id.into(),
                sys::StringList {
                    data: inputs.list(
                        conversation_ids
                            .iter()
                            .map(|item| item.as_str().into())
                            .collect(),
                    ),
                    len: conversation_ids.len(),
                },
                Some(request::conversation_operation_result_list),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 从会话分组中移除会话
    /// - `group_id` 会话分组 ID
    /// - `conversation_ids` 会话 ID 列表
    ///
    /// 成功时返回 `Vec<ConversationOperationResult>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn remove_conversations_from_group(service: &ConversationGroupService, group_id: &str, conversation_ids: &[String]) -> Result<Vec<ConversationOperationResult>> {
    ///     service.remove_conversations_from_group(group_id, conversation_ids).await
    /// }
    /// ```
    pub async fn remove_conversations_from_group(
        &self,
        group_id: &str,
        conversation_ids: &[String],
    ) -> Result<Vec<ConversationOperationResult>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_conversation_group_service_remove_conversations_from_group(
                group_id.into(),
                sys::StringList {
                    data: inputs.list(
                        conversation_ids
                            .iter()
                            .map(|item| item.as_str().into())
                            .collect(),
                    ),
                    len: conversation_ids.len(),
                },
                Some(request::conversation_operation_result_list),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 获取会话分组信息
    /// - `group_id` 会话分组 ID
    ///
    /// 成功时返回 `ConversationGroup`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_conversation_group(service: &ConversationGroupService, group_id: &str) -> Result<ConversationGroup> {
    ///     service.get_conversation_group(group_id).await
    /// }
    /// ```
    pub async fn get_conversation_group(&self, group_id: &str) -> Result<ConversationGroup> {
        request::send(|failure, user_data| unsafe {
            sys::nim_conversation_group_service_get_conversation_group(
                group_id.into(),
                Some(receive_conversation_group),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 获取会话分组列表
    ///
    /// 成功时返回 `Vec<ConversationGroup>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_conversation_group_list(service: &ConversationGroupService) -> Result<Vec<ConversationGroup>> {
    ///     service.get_conversation_group_list().await
    /// }
    /// ```
    pub async fn get_conversation_group_list(&self) -> Result<Vec<ConversationGroup>> {
        request::send(|failure, user_data| unsafe {
            sys::nim_conversation_group_service_get_conversation_group_list(
                Some(receive_conversation_group_list),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 根据会话分组 ID 获取会话分组
    /// - `group_ids` 要查询的会话分组 ID 列表。
    ///
    /// 成功时返回 `Vec<ConversationGroup>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_conversation_group_list_by_ids(service: &ConversationGroupService, group_ids: &[String]) -> Result<Vec<ConversationGroup>> {
    ///     service.get_conversation_group_list_by_ids(group_ids).await
    /// }
    /// ```
    pub async fn get_conversation_group_list_by_ids(
        &self,
        group_ids: &[String],
    ) -> Result<Vec<ConversationGroup>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_conversation_group_service_get_conversation_group_list_by_ids(
                sys::StringList {
                    data: inputs.list(group_ids.iter().map(|item| item.as_str().into()).collect()),
                    len: group_ids.len(),
                },
                Some(receive_conversation_group_list),
                failure,
                user_data,
            )
        })
        .await
    }
}
