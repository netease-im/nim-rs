use crate::*;
impl ChatroomMessageConfig {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::ChatroomMessageConfig {
        sys::ChatroomMessageConfig {
            history_enabled: u8::from(self.history_enabled),
            high_priority: u8::from(self.high_priority),
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::ChatroomMessageConfig) -> Self {
        Self {
            history_enabled: raw.history_enabled != 0,
            high_priority: raw.high_priority != 0,
        }
    }
}
impl UserInfoConfig {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::UserInfoConfig {
        sys::UserInfoConfig {
            user_info_timestamp: self.user_info_timestamp,
            sender_nick: self.sender_nick.as_str().into(),
            sender_avatar: self.sender_avatar.as_str().into(),
            sender_extension: self.sender_extension.as_str().into(),
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::UserInfoConfig) -> Self {
        Self {
            user_info_timestamp: raw.user_info_timestamp,
            sender_nick: text(raw.sender_nick),
            sender_avatar: text(raw.sender_avatar),
            sender_extension: text(raw.sender_extension),
        }
    }
}
impl ChatroomMessage {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::ChatroomMessage {
        sys::ChatroomMessage {
            message_client_id: self.message_client_id.as_str().into(),
            sender_client_type: i32::from(self.sender_client_type),
            create_time: self.create_time,
            sender_id: self.sender_id.as_str().into(),
            room_id: self.room_id.as_str().into(),
            is_self: u8::from(self.is_self),
            attachment_upload_state: i32::from(self.attachment_upload_state),
            sending_state: i32::from(self.sending_state),
            message_type: i32::from(self.message_type),
            sub_type: self.sub_type,
            text: self.text.as_str().into(),
            attachment: self
                .attachment
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            server_extension: optional_view(self.server_extension.as_deref()),
            callback_extension: optional_view(self.callback_extension.as_deref()),
            route_config: self.route_config.to_raw(inputs),
            antispam_config: self.antispam_config.to_raw(inputs),
            notify_target_tags: self.notify_target_tags.as_str().into(),
            message_config: self.message_config.to_raw(inputs),
            user_info_config: self.user_info_config.to_raw(inputs),
            location_info: self
                .location_info
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::ChatroomMessage) -> Self {
        Self {
            message_client_id: text(raw.message_client_id),
            sender_client_type: LoginClientType::from(raw.sender_client_type),
            create_time: raw.create_time,
            sender_id: text(raw.sender_id),
            room_id: text(raw.room_id),
            is_self: raw.is_self != 0,
            attachment_upload_state: MessageAttachmentUploadState::from(
                raw.attachment_upload_state,
            ),
            sending_state: MessageSendingState::from(raw.sending_state),
            message_type: MessageType::from(raw.message_type),
            sub_type: raw.sub_type,
            text: text(raw.text),
            attachment: raw
                .attachment
                .as_ref()
                .map(|v| MessageAttachment::from_raw(v)),
            server_extension: optional_text(raw.server_extension),
            callback_extension: optional_text(raw.callback_extension),
            route_config: MessageRouteConfig::from_raw(&raw.route_config),
            antispam_config: MessageAntispamConfig::from_raw(&raw.antispam_config),
            notify_target_tags: text(raw.notify_target_tags),
            message_config: ChatroomMessageConfig::from_raw(&raw.message_config),
            user_info_config: UserInfoConfig::from_raw(&raw.user_info_config),
            location_info: raw
                .location_info
                .as_ref()
                .map(|v| LocationInfo::from_raw(v)),
        }
    }
}
impl SendChatroomMessageParams {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::SendChatroomMessageParams {
        sys::SendChatroomMessageParams {
            message_config: self.message_config.to_raw(inputs),
            route_config: self.route_config.to_raw(inputs),
            antispam_config: self.antispam_config.to_raw(inputs),
            client_antispam_enabled: u8::from(self.client_antispam_enabled),
            client_antispam_replace: self.client_antispam_replace.as_str().into(),
            receiver_ids: sys::StringList {
                data: inputs.list(
                    self.receiver_ids
                        .iter()
                        .map(|item| item.as_str().into())
                        .collect(),
                ),
                len: self.receiver_ids.len(),
            },
            notify_target_tags: self.notify_target_tags.as_str().into(),
            location_info: self
                .location_info
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
        }
    }
}
impl SendChatroomMessageResult {
    pub(crate) unsafe fn from_raw(raw: &sys::SendChatroomMessageResult) -> Self {
        Self {
            message: ChatroomMessage::from_raw(&raw.message),
            antispam_result: text(raw.antispam_result),
            client_antispam_result: raw
                .client_antispam_result
                .as_ref()
                .map(|v| ClientAntispamResult::from_raw(v)),
        }
    }
}
impl ChatroomMemberQueryOption {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::ChatroomMemberQueryOption {
        sys::ChatroomMemberQueryOption {
            member_roles: sys::ChatroomMemberRoleList {
                data: inputs.list(
                    self.member_roles
                        .iter()
                        .map(|item| i32::from(*item))
                        .collect(),
                ),
                len: self.member_roles.len(),
            },
            only_blocked: u8::from(self.only_blocked),
            only_chat_banned: u8::from(self.only_chat_banned),
            only_online: u8::from(self.only_online),
            page_token: self.page_token.as_str().into(),
            limit: self.limit,
        }
    }
}
impl ChatroomMemberListResult {
    pub(crate) unsafe fn from_raw(raw: &sys::ChatroomMemberListResult) -> Self {
        Self {
            page_token: text(raw.page_token),
            finished: raw.finished != 0,
            member_list: slice(raw.member_list.data, raw.member_list.len)
                .iter()
                .map(|v| ChatroomMember::from_raw(v))
                .collect(),
        }
    }
}
impl ChatroomMessageListOption {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::ChatroomMessageListOption {
        sys::ChatroomMessageListOption {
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
            begin_time: self.begin_time,
            limit: self.limit,
        }
    }
}
impl ChatroomMemberRoleUpdateParams {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::ChatroomMemberRoleUpdateParams {
        sys::ChatroomMemberRoleUpdateParams {
            member_role: i32::from(self.member_role),
            member_level: self
                .member_level
                .as_ref()
                .map_or(std::ptr::null(), std::ptr::from_ref),
            notification_extension: optional_view(self.notification_extension.as_deref()),
        }
    }
}
impl ChatroomSelfMemberUpdateParams {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::ChatroomSelfMemberUpdateParams {
        sys::ChatroomSelfMemberUpdateParams {
            room_nick: optional_view(self.room_nick.as_deref()),
            room_avatar: optional_view(self.room_avatar.as_deref()),
            server_extension: optional_view(self.server_extension.as_deref()),
            notification_enabled: u8::from(self.notification_enabled),
            notification_extension: self.notification_extension.as_str().into(),
            persistence: u8::from(self.persistence),
        }
    }
}
impl ChatroomTagTempChatBannedParams {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::ChatroomTagTempChatBannedParams {
        sys::ChatroomTagTempChatBannedParams {
            target_tag: self.target_tag.as_str().into(),
            notify_target_tags: self.notify_target_tags.as_str().into(),
            duration: self.duration,
            notification_enabled: u8::from(self.notification_enabled),
            notification_extension: self.notification_extension.as_str().into(),
        }
    }
}
impl ChatroomTagMemberOption {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::ChatroomTagMemberOption {
        sys::ChatroomTagMemberOption {
            tag: self.tag.as_str().into(),
            page_token: self.page_token.as_str().into(),
            limit: self.limit,
        }
    }
}
impl ChatroomTagsUpdateParams {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::ChatroomTagsUpdateParams {
        sys::ChatroomTagsUpdateParams {
            tags: self.tags.as_ref().map_or(std::ptr::null(), |item| {
                inputs.keep(sys::StringList {
                    data: inputs.list(item.iter().map(|item| item.as_str().into()).collect()),
                    len: item.len(),
                })
            }),
            notify_target_tags: optional_view(self.notify_target_tags.as_deref()),
            notification_enabled: u8::from(self.notification_enabled),
            notification_extension: self.notification_extension.as_str().into(),
        }
    }
}
impl ChatroomTagMessageOption {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::ChatroomTagMessageOption {
        sys::ChatroomTagMessageOption {
            tags: sys::StringList {
                data: inputs.list(self.tags.iter().map(|item| item.as_str().into()).collect()),
                len: self.tags.len(),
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
            begin_time: self.begin_time,
            end_time: self.end_time,
            limit: self.limit,
            direction: i32::from(self.direction),
        }
    }
}
