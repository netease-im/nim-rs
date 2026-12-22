use crate::*;

impl ConversationOperationResult {
    pub(crate) unsafe fn from_raw(raw: &sys::ConversationOperationResult) -> Self {
        Self {
            conversation_id: text(raw.conversation_id),
            error: error_from(&raw.error),
        }
    }
}
impl MessageStatus {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::MessageStatus {
        sys::MessageStatus {
            error_code: self.error_code,
            read_receipt_sent: u8::from(self.read_receipt_sent),
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::MessageStatus) -> Self {
        Self {
            error_code: raw.error_code,
            read_receipt_sent: raw.read_receipt_sent != 0,
        }
    }
}
impl MessageConfig {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::MessageConfig {
        sys::MessageConfig {
            read_receipt_enabled: u8::from(self.read_receipt_enabled),
            last_message_update_enabled: u8::from(self.last_message_update_enabled),
            history_enabled: u8::from(self.history_enabled),
            roaming_enabled: u8::from(self.roaming_enabled),
            online_sync_enabled: u8::from(self.online_sync_enabled),
            offline_enabled: u8::from(self.offline_enabled),
            unread_enabled: u8::from(self.unread_enabled),
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::MessageConfig) -> Self {
        Self {
            read_receipt_enabled: raw.read_receipt_enabled != 0,
            last_message_update_enabled: raw.last_message_update_enabled != 0,
            history_enabled: raw.history_enabled != 0,
            roaming_enabled: raw.roaming_enabled != 0,
            online_sync_enabled: raw.online_sync_enabled != 0,
            offline_enabled: raw.offline_enabled != 0,
            unread_enabled: raw.unread_enabled != 0,
        }
    }
}
impl MessagePushConfig {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::MessagePushConfig {
        sys::MessagePushConfig {
            push_enabled: u8::from(self.push_enabled),
            push_nick_enabled: u8::from(self.push_nick_enabled),
            push_content: self.push_content.as_str().into(),
            push_payload: self.push_payload.as_str().into(),
            force_push: u8::from(self.force_push),
            force_push_content: self.force_push_content.as_str().into(),
            force_push_account_ids: sys::StringList {
                data: inputs.list(
                    self.force_push_account_ids
                        .iter()
                        .map(|item| item.as_str().into())
                        .collect(),
                ),
                len: self.force_push_account_ids.len(),
            },
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::MessagePushConfig) -> Self {
        Self {
            push_enabled: raw.push_enabled != 0,
            push_nick_enabled: raw.push_nick_enabled != 0,
            push_content: text(raw.push_content),
            push_payload: text(raw.push_payload),
            force_push: raw.force_push != 0,
            force_push_content: text(raw.force_push_content),
            force_push_account_ids: slice(
                raw.force_push_account_ids.data,
                raw.force_push_account_ids.len,
            )
            .iter()
            .map(|v| text(*v))
            .collect(),
        }
    }
}
impl MessageRouteConfig {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::MessageRouteConfig {
        sys::MessageRouteConfig {
            route_enabled: u8::from(self.route_enabled),
            route_environment: optional_view(self.route_environment.as_deref()),
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::MessageRouteConfig) -> Self {
        Self {
            route_enabled: raw.route_enabled != 0,
            route_environment: optional_text(raw.route_environment),
        }
    }
}
impl MessageAntispamConfig {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::MessageAntispamConfig {
        sys::MessageAntispamConfig {
            antispam_enabled: u8::from(self.antispam_enabled),
            antispam_business_id: optional_view(self.antispam_business_id.as_deref()),
            antispam_custom_message: optional_view(self.antispam_custom_message.as_deref()),
            antispam_cheating: optional_view(self.antispam_cheating.as_deref()),
            antispam_extension: optional_view(self.antispam_extension.as_deref()),
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::MessageAntispamConfig) -> Self {
        Self {
            antispam_enabled: raw.antispam_enabled != 0,
            antispam_business_id: optional_text(raw.antispam_business_id),
            antispam_custom_message: optional_text(raw.antispam_custom_message),
            antispam_cheating: optional_text(raw.antispam_cheating),
            antispam_extension: optional_text(raw.antispam_extension),
        }
    }
}
impl MessageRobotConfig {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::MessageRobotConfig {
        sys::MessageRobotConfig {
            account_id: optional_view(self.account_id.as_deref()),
            topic: optional_view(self.topic.as_deref()),
            function: optional_view(self.function.as_deref()),
            custom_content: optional_view(self.custom_content.as_deref()),
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::MessageRobotConfig) -> Self {
        Self {
            account_id: optional_text(raw.account_id),
            topic: optional_text(raw.topic),
            function: optional_text(raw.function),
            custom_content: optional_text(raw.custom_content),
        }
    }
}
impl TopicRefer {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::TopicRefer {
        sys::TopicRefer {
            conversation_id: self.conversation_id.as_str().into(),
            topic_id: self.topic_id.as_str().into(),
            create_time: self.create_time,
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::TopicRefer) -> Self {
        Self {
            conversation_id: text(raw.conversation_id),
            topic_id: text(raw.topic_id),
            create_time: raw.create_time,
        }
    }
}
impl AIRAGInfo {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::AIRAGInfo {
        sys::AIRAGInfo {
            name: self.name.as_str().into(),
            description: self.description.as_str().into(),
            icon: self.icon.as_str().into(),
            url: self.url.as_str().into(),
            title: self.title.as_str().into(),
            time: self.time,
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::AIRAGInfo) -> Self {
        Self {
            name: text(raw.name),
            description: text(raw.description),
            icon: text(raw.icon),
            url: text(raw.url),
            title: text(raw.title),
            time: raw.time,
        }
    }
}
impl MessageAIStreamChunk {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::MessageAIStreamChunk {
        sys::MessageAIStreamChunk {
            content: self.content.as_str().into(),
            message_time: self.message_time,
            chunk_time: self.chunk_time,
            r#type: self.r#type,
            index: self.index,
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::MessageAIStreamChunk) -> Self {
        Self {
            content: text(raw.content),
            message_time: raw.message_time,
            chunk_time: raw.chunk_time,
            r#type: raw.r#type,
            index: raw.index,
        }
    }
}
impl MessageAIConfig {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::MessageAIConfig {
        sys::MessageAIConfig {
            account_id: self.account_id.as_str().into(),
            ai_status: i32::from(self.ai_status),
            ai_stream: u8::from(self.ai_stream),
            ai_stream_status: i32::from(self.ai_stream_status),
            ai_rags: self.ai_rags.as_ref().map_or(std::ptr::null(), |item| {
                inputs.keep(sys::AIRAGInfoList {
                    data: inputs.list(item.iter().map(|item| item.to_raw(inputs)).collect()),
                    len: item.len(),
                })
            }),
            ai_stream_last_chunk: self
                .ai_stream_last_chunk
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::MessageAIConfig) -> Self {
        Self {
            account_id: text(raw.account_id),
            ai_status: MessageAIStatus::from(raw.ai_status),
            ai_stream: raw.ai_stream != 0,
            ai_stream_status: MessageAIStreamStatus::from(raw.ai_stream_status),
            ai_rags: raw.ai_rags.as_ref().map(|v| {
                slice(v.data, v.len)
                    .iter()
                    .map(|v| AIRAGInfo::from_raw(v))
                    .collect()
            }),
            ai_stream_last_chunk: raw
                .ai_stream_last_chunk
                .as_ref()
                .map(|v| MessageAIStreamChunk::from_raw(v)),
        }
    }
}
impl MessageStreamChunk {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::MessageStreamChunk {
        sys::MessageStreamChunk {
            content: self.content.as_str().into(),
            message_time: self.message_time,
            chunk_time: self.chunk_time,
            r#type: self.r#type,
            index: self.index,
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::MessageStreamChunk) -> Self {
        Self {
            content: text(raw.content),
            message_time: raw.message_time,
            chunk_time: raw.chunk_time,
            r#type: raw.r#type,
            index: raw.index,
        }
    }
}
impl MessageStreamConfig {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::MessageStreamConfig {
        sys::MessageStreamConfig {
            status: i32::from(self.status),
            rags: self.rags.as_ref().map_or(std::ptr::null(), |item| {
                inputs.keep(sys::AIRAGInfoList {
                    data: inputs.list(item.iter().map(|item| item.to_raw(inputs)).collect()),
                    len: item.len(),
                })
            }),
            last_chunk: self
                .last_chunk
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::MessageStreamConfig) -> Self {
        Self {
            status: MessageStreamStatus::from(raw.status),
            rags: raw.rags.as_ref().map(|v| {
                slice(v.data, v.len)
                    .iter()
                    .map(|v| AIRAGInfo::from_raw(v))
                    .collect()
            }),
            last_chunk: raw
                .last_chunk
                .as_ref()
                .map(|v| MessageStreamChunk::from_raw(v)),
        }
    }
}
impl Message {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::Message {
        sys::Message {
            message_client_id: self.message_client_id.as_str().into(),
            message_server_id: self.message_server_id.as_str().into(),
            create_time: self.create_time,
            sender_id: self.sender_id.as_str().into(),
            sender_name: self.sender_name.as_str().into(),
            receiver_id: self.receiver_id.as_str().into(),
            conversation_type: i32::from(self.conversation_type),
            conversation_id: self.conversation_id.as_str().into(),
            message_type: i32::from(self.message_type),
            sub_type: self.sub_type,
            audio_state: self.audio_state,
            text: self.text.as_str().into(),
            attachment: self
                .attachment
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            server_extension: optional_view(self.server_extension.as_deref()),
            local_extension: optional_view(self.local_extension.as_deref()),
            callback_extension: optional_view(self.callback_extension.as_deref()),
            sending_state: self
                .sending_state
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(i32::from(*item))),
            attachment_upload_state: self
                .attachment_upload_state
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(i32::from(*item))),
            message_status: self.message_status.to_raw(inputs),
            message_config: self.message_config.to_raw(inputs),
            push_config: self.push_config.to_raw(inputs),
            route_config: self.route_config.to_raw(inputs),
            antispam_config: self.antispam_config.to_raw(inputs),
            robot_config: self.robot_config.to_raw(inputs),
            thread_root: self
                .thread_root
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            thread_reply: self
                .thread_reply
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            topic_refer: self
                .topic_refer
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            is_self: u8::from(self.is_self),
            is_deleted: u8::from(self.is_deleted),
            ai_config: self
                .ai_config
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            stream_config: self
                .stream_config
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            modify_time: self
                .modify_time
                .as_ref()
                .map_or(std::ptr::null(), std::ptr::from_ref),
            modify_account_id: optional_view(self.modify_account_id.as_deref()),
            message_source: i32::from(self.message_source),
            from_client_type: i32::from(self.from_client_type),
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::Message) -> Self {
        Self {
            message_client_id: text(raw.message_client_id),
            message_server_id: text(raw.message_server_id),
            create_time: raw.create_time,
            sender_id: text(raw.sender_id),
            sender_name: text(raw.sender_name),
            receiver_id: text(raw.receiver_id),
            conversation_type: ConversationType::from(raw.conversation_type),
            conversation_id: text(raw.conversation_id),
            message_type: MessageType::from(raw.message_type),
            sub_type: raw.sub_type,
            audio_state: raw.audio_state,
            text: text(raw.text),
            attachment: raw
                .attachment
                .as_ref()
                .map(|v| MessageAttachment::from_raw(v)),
            server_extension: optional_text(raw.server_extension),
            local_extension: optional_text(raw.local_extension),
            callback_extension: optional_text(raw.callback_extension),
            sending_state: raw
                .sending_state
                .as_ref()
                .map(|v| MessageSendingState::from(*v)),
            attachment_upload_state: raw
                .attachment_upload_state
                .as_ref()
                .map(|v| MessageAttachmentUploadState::from(*v)),
            message_status: MessageStatus::from_raw(&raw.message_status),
            message_config: MessageConfig::from_raw(&raw.message_config),
            push_config: MessagePushConfig::from_raw(&raw.push_config),
            route_config: MessageRouteConfig::from_raw(&raw.route_config),
            antispam_config: MessageAntispamConfig::from_raw(&raw.antispam_config),
            robot_config: MessageRobotConfig::from_raw(&raw.robot_config),
            thread_root: raw.thread_root.as_ref().map(|v| MessageRefer::from_raw(v)),
            thread_reply: raw.thread_reply.as_ref().map(|v| MessageRefer::from_raw(v)),
            topic_refer: raw.topic_refer.as_ref().map(|v| TopicRefer::from_raw(v)),
            is_self: raw.is_self != 0,
            is_deleted: raw.is_deleted != 0,
            ai_config: raw.ai_config.as_ref().map(|v| MessageAIConfig::from_raw(v)),
            stream_config: raw
                .stream_config
                .as_ref()
                .map(|v| MessageStreamConfig::from_raw(v)),
            modify_time: raw.modify_time.as_ref().map(|v| *v),
            modify_account_id: optional_text(raw.modify_account_id),
            message_source: MessageSource::from(raw.message_source),
            from_client_type: LoginClientType::from(raw.from_client_type),
        }
    }
}
impl AIModelCallContent {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::AIModelCallContent {
        sys::AIModelCallContent {
            msg: self.msg.as_str().into(),
            r#type: self.r#type,
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::AIModelCallContent) -> Self {
        Self {
            msg: text(raw.msg),
            r#type: raw.r#type,
        }
    }
}
impl AIModelCallMessage {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::AIModelCallMessage {
        sys::AIModelCallMessage {
            role: i32::from(self.role),
            msg: self.msg.as_str().into(),
            r#type: self.r#type,
        }
    }
}
impl AIModelConfigParams {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::AIModelConfigParams {
        sys::AIModelConfigParams {
            prompt: optional_view(self.prompt.as_deref()),
            max_tokens: self
                .max_tokens
                .as_ref()
                .map_or(std::ptr::null(), std::ptr::from_ref),
            top_p: self
                .top_p
                .as_ref()
                .map_or(std::ptr::null(), std::ptr::from_ref),
            temperature: self
                .temperature
                .as_ref()
                .map_or(std::ptr::null(), std::ptr::from_ref),
        }
    }
}
impl MessageAIConfigParams {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::MessageAIConfigParams {
        sys::MessageAIConfigParams {
            account_id: self.account_id.as_str().into(),
            ai_stream: u8::from(self.ai_stream),
            content: self
                .content
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            messages: self.messages.as_ref().map_or(std::ptr::null(), |item| {
                inputs.keep(sys::AIModelCallMessageList {
                    data: inputs.list(item.iter().map(|item| item.to_raw(inputs)).collect()),
                    len: item.len(),
                })
            }),
            prompt_variables: optional_view(self.prompt_variables.as_deref()),
            model_config_params: self
                .model_config_params
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
        }
    }
}
impl MessageTargetConfig {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::MessageTargetConfig {
        sys::MessageTargetConfig {
            inclusive: u8::from(self.inclusive),
            receiver_ids: sys::StringList {
                data: inputs.list(
                    self.receiver_ids
                        .iter()
                        .map(|item| item.as_str().into())
                        .collect(),
                ),
                len: self.receiver_ids.len(),
            },
            new_member_visible: u8::from(self.new_member_visible),
        }
    }
}
impl SendMessageParams {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::SendMessageParams {
        sys::SendMessageParams {
            message_config: self.message_config.to_raw(inputs),
            route_config: self.route_config.to_raw(inputs),
            push_config: self.push_config.to_raw(inputs),
            antispam_config: self.antispam_config.to_raw(inputs),
            robot_config: self.robot_config.to_raw(inputs),
            client_antispam_enabled: u8::from(self.client_antispam_enabled),
            client_antispam_replace: self.client_antispam_replace.as_str().into(),
            ai_config: self
                .ai_config
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            target_config: self
                .target_config
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
        }
    }
}
impl ClientAntispamResult {
    pub(crate) unsafe fn from_raw(raw: &sys::ClientAntispamResult) -> Self {
        Self {
            operate_type: ClientAntispamOperateType::from(raw.operate_type),
            replaced_text: text(raw.replaced_text),
        }
    }
}
impl SendMessageResult {
    pub(crate) unsafe fn from_raw(raw: &sys::SendMessageResult) -> Self {
        Self {
            message: Message::from_raw(&raw.message),
            antispam_result: optional_text(raw.antispam_result),
            client_antispam_result: raw
                .client_antispam_result
                .as_ref()
                .map(|v| ClientAntispamResult::from_raw(v)),
        }
    }
}
impl AntispamConfig {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::AntispamConfig {
        sys::AntispamConfig {
            antispam_business_id: self.antispam_business_id.as_str().into(),
        }
    }
}
impl Postscript {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::Postscript {
        sys::Postscript {
            from_account: self.from_account.as_str().into(),
            time: self.time,
            content: self.content.as_str().into(),
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::Postscript) -> Self {
        Self {
            from_account: text(raw.from_account),
            time: raw.time,
            content: text(raw.content),
        }
    }
}
impl User {
    pub(crate) unsafe fn from_raw(raw: &sys::User) -> Self {
        Self {
            account_id: text(raw.account_id),
            name: optional_text(raw.name),
            avatar: optional_text(raw.avatar),
            sign: optional_text(raw.sign),
            email: optional_text(raw.email),
            birthday: optional_text(raw.birthday),
            mobile: optional_text(raw.mobile),
            gender: raw.gender.as_ref().map(|v| *v),
            server_extension: optional_text(raw.server_extension),
            create_time: raw.create_time,
            update_time: raw.update_time,
        }
    }
}
impl LocationInfo {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::LocationInfo {
        sys::LocationInfo {
            x: self.x.as_ref().map_or(std::ptr::null(), std::ptr::from_ref),
            y: self.y.as_ref().map_or(std::ptr::null(), std::ptr::from_ref),
            z: self.z.as_ref().map_or(std::ptr::null(), std::ptr::from_ref),
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::LocationInfo) -> Self {
        Self {
            x: raw.x.as_ref().map(|v| *v),
            y: raw.y.as_ref().map(|v| *v),
            z: raw.z.as_ref().map(|v| *v),
        }
    }
}
impl ChatroomLocationConfig {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::ChatroomLocationConfig {
        sys::ChatroomLocationConfig {
            location_info: self.location_info.to_raw(inputs),
            distance: self
                .distance
                .as_ref()
                .map_or(std::ptr::null(), std::ptr::from_ref),
        }
    }
}
impl ChatroomInfo {
    pub(crate) unsafe fn from_raw(raw: &sys::ChatroomInfo) -> Self {
        Self {
            room_id: text(raw.room_id),
            room_name: text(raw.room_name),
            announcement: text(raw.announcement),
            live_url: text(raw.live_url),
            is_valid_room: raw.is_valid_room != 0,
            server_extension: text(raw.server_extension),
            queue_level_mode: ChatroomQueueLevelMode::from(raw.queue_level_mode),
            creator_account_id: text(raw.creator_account_id),
            online_user_count: raw.online_user_count,
            chat_banned: raw.chat_banned != 0,
        }
    }
}
