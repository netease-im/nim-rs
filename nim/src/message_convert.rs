use crate::*;
impl ModifyMessageParams {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::ModifyMessageParams {
        sys::ModifyMessageParams {
            sub_type: self
                .sub_type
                .as_ref()
                .map_or(std::ptr::null(), std::ptr::from_ref),
            text: optional_view(self.text.as_deref()),
            attachment: self
                .attachment
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            server_extension: optional_view(self.server_extension.as_deref()),
            antispam_config: self
                .antispam_config
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            route_config: self
                .route_config
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            push_config: self
                .push_config
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            client_antispam_enabled: u8::from(self.client_antispam_enabled),
            client_antispam_replace: optional_view(self.client_antispam_replace.as_deref()),
        }
    }
}
impl ModifyMessageResult {
    pub(crate) unsafe fn from_raw(raw: &sys::ModifyMessageResult) -> Self {
        Self {
            message: Message::from_raw(&raw.message),
            error_code: raw.error_code,
            antispam_result: text(raw.antispam_result),
            client_antispam_result: ClientAntispamResult::from_raw(&raw.client_antispam_result),
        }
    }
}
impl MessageRevokeParams {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::MessageRevokeParams {
        sys::MessageRevokeParams {
            postscript: optional_view(self.postscript.as_deref()),
            server_extension: optional_view(self.server_extension.as_deref()),
            push_content: optional_view(self.push_content.as_deref()),
            push_payload: optional_view(self.push_payload.as_deref()),
            env: optional_view(self.env.as_deref()),
        }
    }
}
impl MessageListOption {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::MessageListOption {
        sys::MessageListOption {
            message_types: sys::MessageTypeList {
                data: inputs.list(
                    self.message_types
                        .iter()
                        .map(|item| i32::from(*item))
                        .collect(),
                ),
                len: self.message_types.len(),
            },
            conversation_id: self.conversation_id.as_str().into(),
            begin_time: self.begin_time,
            end_time: self.end_time,
            limit: self.limit,
            anchor_message: self
                .anchor_message
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            reverse: u8::from(self.reverse),
            direction: i32::from(self.direction),
            strict_mode: u8::from(self.strict_mode),
            only_query_local: u8::from(self.only_query_local),
        }
    }
}
impl MessageListResult {
    pub(crate) unsafe fn from_raw(raw: &sys::MessageListResult) -> Self {
        Self {
            messages: slice(raw.messages.data, raw.messages.len)
                .iter()
                .map(|v| Message::from_raw(v))
                .collect(),
            anchor_message: raw.anchor_message.as_ref().map(|v| Message::from_raw(v)),
            has_more: raw.has_more != 0,
        }
    }
}
impl CloudMessageListOption {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::CloudMessageListOption {
        sys::CloudMessageListOption {
            conversation_id: self.conversation_id.as_str().into(),
            begin_time: self.begin_time,
            end_time: self.end_time,
            limit: self.limit,
            direction: i32::from(self.direction),
            message_types: sys::MessageTypeList {
                data: inputs.list(
                    self.message_types
                        .iter()
                        .map(|item| i32::from(*item))
                        .collect(),
                ),
                len: self.message_types.len(),
            },
            anchor_message: self
                .anchor_message
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
        }
    }
}
impl ThreadMessageListOption {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::ThreadMessageListOption {
        sys::ThreadMessageListOption {
            message_refer: self.message_refer.to_raw(inputs),
            begin_time: self
                .begin_time
                .as_ref()
                .map_or(std::ptr::null(), std::ptr::from_ref),
            end_time: self
                .end_time
                .as_ref()
                .map_or(std::ptr::null(), std::ptr::from_ref),
            exclude_message_server_id: optional_view(self.exclude_message_server_id.as_deref()),
            limit: self
                .limit
                .as_ref()
                .map_or(std::ptr::null(), std::ptr::from_ref),
            direction: self
                .direction
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(i32::from(*item))),
        }
    }
}
impl ThreadMessageListResult {
    pub(crate) unsafe fn from_raw(raw: &sys::ThreadMessageListResult) -> Self {
        Self {
            message: Message::from_raw(&raw.message),
            timestamp: raw.timestamp,
            reply_count: raw.reply_count,
            reply_list: slice(raw.reply_list.data, raw.reply_list.len)
                .iter()
                .map(|v| Message::from_raw(v))
                .collect(),
        }
    }
}
impl ClearHistoryMessageOption {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::ClearHistoryMessageOption {
        sys::ClearHistoryMessageOption {
            conversation_id: self.conversation_id.as_str().into(),
            delete_roam: u8::from(self.delete_roam),
            online_sync: u8::from(self.online_sync),
            server_extension: optional_view(self.server_extension.as_deref()),
            clear_mode: i32::from(self.clear_mode),
        }
    }
}
impl ClearLocalMessageParams {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::ClearLocalMessageParams {
        sys::ClearLocalMessageParams {
            anchor_time: self.anchor_time,
            delete_conversation: u8::from(self.delete_conversation),
        }
    }
}
impl MessageInsertParams {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::MessageInsertParams {
        sys::MessageInsertParams {
            conversation_id: self.conversation_id.as_str().into(),
            sender_id: optional_view(self.sender_id.as_deref()),
            create_time: self
                .create_time
                .as_ref()
                .map_or(std::ptr::null(), std::ptr::from_ref),
            last_message_update_enabled: u8::from(self.last_message_update_enabled),
            unread_enabled: u8::from(self.unread_enabled),
        }
    }
}
impl UpdateLocalMessageParams {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::UpdateLocalMessageParams {
        sys::UpdateLocalMessageParams {
            sub_type: self
                .sub_type
                .as_ref()
                .map_or(std::ptr::null(), std::ptr::from_ref),
            text: optional_view(self.text.as_deref()),
            attachment: self
                .attachment
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            local_extension: optional_view(self.local_extension.as_deref()),
            sending_state: self
                .sending_state
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(i32::from(*item))),
        }
    }
}
impl TextTranslateParams {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::TextTranslateParams {
        sys::TextTranslateParams {
            text: self.text.as_str().into(),
            source_language: optional_view(self.source_language.as_deref()),
            target_language: self.target_language.as_str().into(),
        }
    }
}
impl TextTranslationResult {
    pub(crate) unsafe fn from_raw(raw: &sys::TextTranslationResult) -> Self {
        Self {
            translated_text: text(raw.translated_text),
            source_language: text(raw.source_language),
            target_language: text(raw.target_language),
        }
    }
}
impl MessagePin {
    pub(crate) unsafe fn from_raw(raw: &sys::MessagePin) -> Self {
        Self {
            message_refer: MessageRefer::from_raw(&raw.message_refer),
            operator_id: text(raw.operator_id),
            server_extension: optional_text(raw.server_extension),
            create_time: raw.create_time,
            update_time: raw.update_time,
        }
    }
}
impl MessageQuickCommentPushConfig {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::MessageQuickCommentPushConfig {
        sys::MessageQuickCommentPushConfig {
            need_push: u8::from(self.need_push),
            need_badge: u8::from(self.need_badge),
            push_title: self.push_title.as_str().into(),
            push_content: self.push_content.as_str().into(),
            push_payload: self.push_payload.as_str().into(),
        }
    }
}
impl MessageQuickComment {
    pub(crate) unsafe fn from_raw(raw: &sys::MessageQuickComment) -> Self {
        Self {
            message_refer: MessageRefer::from_raw(&raw.message_refer),
            operator_id: text(raw.operator_id),
            index: raw.index,
            server_extension: optional_text(raw.server_extension),
            create_time: raw.create_time.as_ref().map(|v| *v),
        }
    }
}
impl AddCollectionParams {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::AddCollectionParams {
        sys::AddCollectionParams {
            collection_type: self.collection_type,
            collection_data: self.collection_data.as_str().into(),
            server_extension: optional_view(self.server_extension.as_deref()),
            unique_id: optional_view(self.unique_id.as_deref()),
        }
    }
}
impl Collection {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::Collection {
        sys::Collection {
            collection_id: self.collection_id.as_str().into(),
            collection_type: self.collection_type,
            collection_data: self.collection_data.as_str().into(),
            server_extension: optional_view(self.server_extension.as_deref()),
            unique_id: optional_view(self.unique_id.as_deref()),
            create_time: self.create_time,
            update_time: self.update_time,
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::Collection) -> Self {
        Self {
            collection_id: text(raw.collection_id),
            collection_type: raw.collection_type,
            collection_data: text(raw.collection_data),
            server_extension: optional_text(raw.server_extension),
            unique_id: optional_text(raw.unique_id),
            create_time: raw.create_time,
            update_time: raw.update_time,
        }
    }
}
impl CollectionOption {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::CollectionOption {
        sys::CollectionOption {
            begin_time: self.begin_time,
            end_time: self.end_time,
            anchor_collection: self
                .anchor_collection
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            direction: i32::from(self.direction),
            limit: self.limit,
            collection_type: self.collection_type,
        }
    }
}
impl CollectionListResult {
    pub(crate) unsafe fn from_raw(raw: &sys::CollectionListResult) -> Self {
        Self {
            total_count: raw.total_count,
            collection_list: slice(raw.collection_list.data, raw.collection_list.len)
                .iter()
                .map(|v| Collection::from_raw(v))
                .collect(),
        }
    }
}
impl P2PMessageReadReceipt {
    pub(crate) unsafe fn from_raw(raw: &sys::P2PMessageReadReceipt) -> Self {
        Self {
            conversation_id: text(raw.conversation_id),
            timestamp: raw.timestamp,
            action_time: raw.action_time,
        }
    }
}
impl TeamMessageReadReceipt {
    pub(crate) unsafe fn from_raw(raw: &sys::TeamMessageReadReceipt) -> Self {
        Self {
            conversation_id: text(raw.conversation_id),
            message_server_id: text(raw.message_server_id),
            message_client_id: text(raw.message_client_id),
            read_count: raw.read_count,
            unread_count: raw.unread_count,
            latest_read_account: optional_text(raw.latest_read_account),
        }
    }
}
impl TeamMessageReadReceiptDetail {
    pub(crate) unsafe fn from_raw(raw: &sys::TeamMessageReadReceiptDetail) -> Self {
        Self {
            read_receipt: TeamMessageReadReceipt::from_raw(&raw.read_receipt),
            read_account_list: slice(raw.read_account_list.data, raw.read_account_list.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
            unread_account_list: slice(raw.unread_account_list.data, raw.unread_account_list.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
        }
    }
}
impl VoiceToTextParams {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::VoiceToTextParams {
        sys::VoiceToTextParams {
            voice_path: self.voice_path.as_str().into(),
            voice_url: self.voice_url.as_str().into(),
            mime_type: self.mime_type.as_str().into(),
            sample_rate: self.sample_rate.as_str().into(),
            duration: self.duration,
            scene_name: self.scene_name.as_str().into(),
        }
    }
}
impl MessageSearchParams {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::MessageSearchParams {
        sys::MessageSearchParams {
            keyword: self.keyword.as_str().into(),
            begin_time: self.begin_time,
            end_time: self.end_time,
            conversation_limit: self.conversation_limit,
            message_limit: self.message_limit,
            sort_order: i32::from(self.sort_order),
            p2p_account_ids: sys::StringList {
                data: inputs.list(
                    self.p2p_account_ids
                        .iter()
                        .map(|item| item.as_str().into())
                        .collect(),
                ),
                len: self.p2p_account_ids.len(),
            },
            team_ids: sys::StringList {
                data: inputs.list(
                    self.team_ids
                        .iter()
                        .map(|item| item.as_str().into())
                        .collect(),
                ),
                len: self.team_ids.len(),
            },
            sender_account_ids: sys::StringList {
                data: inputs.list(
                    self.sender_account_ids
                        .iter()
                        .map(|item| item.as_str().into())
                        .collect(),
                ),
                len: self.sender_account_ids.len(),
            },
            message_types: sys::MessageTypeList {
                data: inputs.list(
                    self.message_types
                        .iter()
                        .map(|item| i32::from(*item))
                        .collect(),
                ),
                len: self.message_types.len(),
            },
            message_sub_types: sys::Uint32TList {
                data: self.message_sub_types.as_ptr(),
                len: self.message_sub_types.len(),
            },
        }
    }
}
impl MessageSearchExParams {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::MessageSearchExParams {
        sys::MessageSearchExParams {
            conversation_id: optional_view(self.conversation_id.as_deref()),
            keyword_list: self.keyword_list.as_ref().map_or(std::ptr::null(), |item| {
                inputs.keep(sys::StringList {
                    data: inputs.list(item.iter().map(|item| item.as_str().into()).collect()),
                    len: item.len(),
                })
            }),
            keyword_match_type: i32::from(self.keyword_match_type),
            sender_account_ids: self
                .sender_account_ids
                .as_ref()
                .map_or(std::ptr::null(), |item| {
                    inputs.keep(sys::StringList {
                        data: inputs.list(item.iter().map(|item| item.as_str().into()).collect()),
                        len: item.len(),
                    })
                }),
            message_types: self
                .message_types
                .as_ref()
                .map_or(std::ptr::null(), |item| {
                    inputs.keep(sys::MessageTypeList {
                        data: inputs.list(item.iter().map(|item| i32::from(*item)).collect()),
                        len: item.len(),
                    })
                }),
            message_subtypes: self
                .message_subtypes
                .as_ref()
                .map_or(std::ptr::null(), |item| {
                    inputs.keep(sys::Int32TList {
                        data: item.as_ptr(),
                        len: item.len(),
                    })
                }),
            search_start_time: self.search_start_time,
            search_time_period: self.search_time_period,
            direction: i32::from(self.direction),
            strategy: i32::from(self.strategy),
            limit: self.limit,
            page_token: optional_view(self.page_token.as_deref()),
            total_count: u8::from(self.total_count),
            tokenizer: u8::from(self.tokenizer),
        }
    }
}
impl MessageSearchItem {
    pub(crate) unsafe fn from_raw(raw: &sys::MessageSearchItem) -> Self {
        Self {
            conversation_id: text(raw.conversation_id),
            messages: slice(raw.messages.data, raw.messages.len)
                .iter()
                .map(|v| Message::from_raw(v))
                .collect(),
            count: raw.count,
        }
    }
}
impl MessageSearchResult {
    pub(crate) unsafe fn from_raw(raw: &sys::MessageSearchResult) -> Self {
        Self {
            count: raw.count,
            items: slice(raw.items.data, raw.items.len)
                .iter()
                .map(|v| MessageSearchItem::from_raw(v))
                .collect(),
            next_page_token: text(raw.next_page_token),
        }
    }
}
impl MessageAIStreamStopParams {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::MessageAIStreamStopParams {
        sys::MessageAIStreamStopParams {
            operation_type: i32::from(self.operation_type),
            update_content: optional_view(self.update_content.as_deref()),
        }
    }
}
impl MessageAIRegenParams {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::MessageAIRegenParams {
        sys::MessageAIRegenParams {
            operation_type: i32::from(self.operation_type),
        }
    }
}
impl MessageRevokeNotification {
    pub(crate) unsafe fn from_raw(raw: &sys::MessageRevokeNotification) -> Self {
        Self {
            message_refer: MessageRefer::from_raw(&raw.message_refer),
            message: raw.message.as_ref().map(|v| Message::from_raw(v)),
            server_extension: optional_text(raw.server_extension),
            postscript: optional_text(raw.postscript),
            revoke_account_id: text(raw.revoke_account_id),
            revoke_type: MessageRevokeType::from(raw.revoke_type),
            callback_extension: optional_text(raw.callback_extension),
            notification_source: NotificationSource::from(raw.notification_source),
        }
    }
}
impl MessagePinNotification {
    pub(crate) unsafe fn from_raw(raw: &sys::MessagePinNotification) -> Self {
        Self {
            pin_state: MessagePinState::from(raw.pin_state),
            pin: MessagePin::from_raw(&raw.pin),
        }
    }
}
impl MessageQuickCommentNotification {
    pub(crate) unsafe fn from_raw(raw: &sys::MessageQuickCommentNotification) -> Self {
        Self {
            operation_type: MessageQuickCommentType::from(raw.operation_type),
            quick_comment: MessageQuickComment::from_raw(&raw.quick_comment),
        }
    }
}
impl MessageDeletedNotification {
    pub(crate) unsafe fn from_raw(raw: &sys::MessageDeletedNotification) -> Self {
        Self {
            message_refer: MessageRefer::from_raw(&raw.message_refer),
            message: raw.message.as_ref().map(|v| Message::from_raw(v)),
            delete_time: raw.delete_time,
            server_extension: optional_text(raw.server_extension),
        }
    }
}
impl ClearHistoryNotification {
    pub(crate) unsafe fn from_raw(raw: &sys::ClearHistoryNotification) -> Self {
        Self {
            conversation_id: text(raw.conversation_id),
            delete_time: raw.delete_time,
            server_extension: optional_text(raw.server_extension),
        }
    }
}
