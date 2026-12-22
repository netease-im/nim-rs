use crate::*;

impl ChatroomUpdateParams {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::ChatroomUpdateParams {
        sys::ChatroomUpdateParams {
            room_name: optional_view(self.room_name.as_deref()),
            announcement: optional_view(self.announcement.as_deref()),
            live_url: optional_view(self.live_url.as_deref()),
            server_extension: optional_view(self.server_extension.as_deref()),
            notification_enabled: u8::from(self.notification_enabled),
            notification_extension: self.notification_extension.as_str().into(),
            queue_level_mode: self
                .queue_level_mode
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(i32::from(*item))),
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::ChatroomUpdateParams) -> Self {
        Self {
            room_name: optional_text(raw.room_name),
            announcement: optional_text(raw.announcement),
            live_url: optional_text(raw.live_url),
            server_extension: optional_text(raw.server_extension),
            notification_enabled: raw.notification_enabled != 0,
            notification_extension: text(raw.notification_extension),
            queue_level_mode: raw
                .queue_level_mode
                .as_ref()
                .map(|v| ChatroomQueueLevelMode::from(*v)),
        }
    }
}
impl ChatroomEnterInfo {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::ChatroomEnterInfo {
        sys::ChatroomEnterInfo {
            room_nick: self.room_nick.as_str().into(),
            room_avatar: self.room_avatar.as_str().into(),
            enter_time: self.enter_time,
            client_type: self.client_type,
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::ChatroomEnterInfo) -> Self {
        Self {
            room_nick: text(raw.room_nick),
            room_avatar: text(raw.room_avatar),
            enter_time: raw.enter_time,
            client_type: raw.client_type,
        }
    }
}
impl ChatroomMember {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::ChatroomMember {
        sys::ChatroomMember {
            room_id: self.room_id.as_str().into(),
            account_id: self.account_id.as_str().into(),
            member_role: i32::from(self.member_role),
            member_level: self
                .member_level
                .as_ref()
                .map_or(std::ptr::null(), std::ptr::from_ref),
            room_nick: optional_view(self.room_nick.as_deref()),
            room_avatar: optional_view(self.room_avatar.as_deref()),
            server_extension: optional_view(self.server_extension.as_deref()),
            is_online: u8::from(self.is_online),
            blocked: u8::from(self.blocked),
            chat_banned: u8::from(self.chat_banned),
            temp_chat_banned: u8::from(self.temp_chat_banned),
            temp_chat_banned_duration: self.temp_chat_banned_duration,
            tags: sys::StringList {
                data: inputs.list(self.tags.iter().map(|item| item.as_str().into()).collect()),
                len: self.tags.len(),
            },
            notify_target_tags: self.notify_target_tags.as_str().into(),
            enter_time: self.enter_time,
            update_time: self.update_time,
            valid: u8::from(self.valid),
            multi_enter_info: sys::ChatroomEnterInfoList {
                data: inputs.list(
                    self.multi_enter_info
                        .iter()
                        .map(|item| item.to_raw(inputs))
                        .collect(),
                ),
                len: self.multi_enter_info.len(),
            },
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::ChatroomMember) -> Self {
        Self {
            room_id: text(raw.room_id),
            account_id: text(raw.account_id),
            member_role: ChatroomMemberRole::from(raw.member_role),
            member_level: raw.member_level.as_ref().map(|v| *v),
            room_nick: optional_text(raw.room_nick),
            room_avatar: optional_text(raw.room_avatar),
            server_extension: optional_text(raw.server_extension),
            is_online: raw.is_online != 0,
            blocked: raw.blocked != 0,
            chat_banned: raw.chat_banned != 0,
            temp_chat_banned: raw.temp_chat_banned != 0,
            temp_chat_banned_duration: raw.temp_chat_banned_duration,
            tags: slice(raw.tags.data, raw.tags.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
            notify_target_tags: text(raw.notify_target_tags),
            enter_time: raw.enter_time,
            update_time: raw.update_time,
            valid: raw.valid != 0,
            multi_enter_info: slice(raw.multi_enter_info.data, raw.multi_enter_info.len)
                .iter()
                .map(|v| ChatroomEnterInfo::from_raw(v))
                .collect(),
        }
    }
}
impl ChatroomNotificationAttachment {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::ChatroomNotificationAttachment {
        sys::ChatroomNotificationAttachment {
            r#type: i32::from(self.r#type),
            target_ids: sys::StringList {
                data: inputs.list(
                    self.target_ids
                        .iter()
                        .map(|item| item.as_str().into())
                        .collect(),
                ),
                len: self.target_ids.len(),
            },
            target_nicks: sys::StringList {
                data: inputs.list(
                    self.target_nicks
                        .iter()
                        .map(|item| item.as_str().into())
                        .collect(),
                ),
                len: self.target_nicks.len(),
            },
            target_tag: optional_view(self.target_tag.as_deref()),
            operator_id: self.operator_id.as_str().into(),
            operator_nick: self.operator_nick.as_str().into(),
            notification_extension: optional_view(self.notification_extension.as_deref()),
            tags: sys::StringList {
                data: inputs.list(self.tags.iter().map(|item| item.as_str().into()).collect()),
                len: self.tags.len(),
            },
            chatroom_update_params: self
                .chatroom_update_params
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            chatroom_member: self
                .chatroom_member
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
        }
    }
    pub(crate) unsafe fn from_raw(
        raw: &sys::ChatroomNotificationAttachment,
        payload: String,
    ) -> Self {
        Self {
            raw: payload,
            r#type: ChatroomMessageNotificationType::from(raw.r#type),
            target_ids: slice(raw.target_ids.data, raw.target_ids.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
            target_nicks: slice(raw.target_nicks.data, raw.target_nicks.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
            target_tag: optional_text(raw.target_tag),
            operator_id: text(raw.operator_id),
            operator_nick: text(raw.operator_nick),
            notification_extension: optional_text(raw.notification_extension),
            tags: slice(raw.tags.data, raw.tags.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
            chatroom_update_params: raw
                .chatroom_update_params
                .as_ref()
                .map(|v| ChatroomUpdateParams::from_raw(v)),
            chatroom_member: raw
                .chatroom_member
                .as_ref()
                .map(|v| ChatroomMember::from_raw(v)),
        }
    }
}
impl ChatroomMessageRevokeNotificationAttachment {
    pub(crate) fn to_raw(
        &self,
        inputs: &Inputs,
    ) -> sys::ChatroomMessageRevokeNotificationAttachment {
        sys::ChatroomMessageRevokeNotificationAttachment {
            r#type: i32::from(self.r#type),
            target_ids: sys::StringList {
                data: inputs.list(
                    self.target_ids
                        .iter()
                        .map(|item| item.as_str().into())
                        .collect(),
                ),
                len: self.target_ids.len(),
            },
            target_nicks: sys::StringList {
                data: inputs.list(
                    self.target_nicks
                        .iter()
                        .map(|item| item.as_str().into())
                        .collect(),
                ),
                len: self.target_nicks.len(),
            },
            target_tag: optional_view(self.target_tag.as_deref()),
            operator_id: self.operator_id.as_str().into(),
            operator_nick: self.operator_nick.as_str().into(),
            notification_extension: optional_view(self.notification_extension.as_deref()),
            tags: sys::StringList {
                data: inputs.list(self.tags.iter().map(|item| item.as_str().into()).collect()),
                len: self.tags.len(),
            },
            chatroom_update_params: self
                .chatroom_update_params
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            chatroom_member: self
                .chatroom_member
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            message_client_id: self.message_client_id.as_str().into(),
            message_time: self.message_time,
        }
    }
    pub(crate) unsafe fn from_raw(
        raw: &sys::ChatroomMessageRevokeNotificationAttachment,
        payload: String,
    ) -> Self {
        Self {
            raw: payload,
            r#type: ChatroomMessageNotificationType::from(raw.r#type),
            target_ids: slice(raw.target_ids.data, raw.target_ids.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
            target_nicks: slice(raw.target_nicks.data, raw.target_nicks.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
            target_tag: optional_text(raw.target_tag),
            operator_id: text(raw.operator_id),
            operator_nick: text(raw.operator_nick),
            notification_extension: optional_text(raw.notification_extension),
            tags: slice(raw.tags.data, raw.tags.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
            chatroom_update_params: raw
                .chatroom_update_params
                .as_ref()
                .map(|v| ChatroomUpdateParams::from_raw(v)),
            chatroom_member: raw
                .chatroom_member
                .as_ref()
                .map(|v| ChatroomMember::from_raw(v)),
            message_client_id: text(raw.message_client_id),
            message_time: raw.message_time,
        }
    }
}
impl ChatroomQueueElement {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::ChatroomQueueElement {
        sys::ChatroomQueueElement {
            key: self.key.as_str().into(),
            value: self.value.as_str().into(),
            account_id: optional_view(self.account_id.as_deref()),
            nick: optional_view(self.nick.as_deref()),
            extension: optional_view(self.extension.as_deref()),
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::ChatroomQueueElement) -> Self {
        Self {
            key: text(raw.key),
            value: text(raw.value),
            account_id: optional_text(raw.account_id),
            nick: optional_text(raw.nick),
            extension: optional_text(raw.extension),
        }
    }
}
impl ChatroomQueueNotificationAttachment {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::ChatroomQueueNotificationAttachment {
        sys::ChatroomQueueNotificationAttachment {
            r#type: i32::from(self.r#type),
            target_ids: sys::StringList {
                data: inputs.list(
                    self.target_ids
                        .iter()
                        .map(|item| item.as_str().into())
                        .collect(),
                ),
                len: self.target_ids.len(),
            },
            target_nicks: sys::StringList {
                data: inputs.list(
                    self.target_nicks
                        .iter()
                        .map(|item| item.as_str().into())
                        .collect(),
                ),
                len: self.target_nicks.len(),
            },
            target_tag: optional_view(self.target_tag.as_deref()),
            operator_id: self.operator_id.as_str().into(),
            operator_nick: self.operator_nick.as_str().into(),
            notification_extension: optional_view(self.notification_extension.as_deref()),
            tags: sys::StringList {
                data: inputs.list(self.tags.iter().map(|item| item.as_str().into()).collect()),
                len: self.tags.len(),
            },
            chatroom_update_params: self
                .chatroom_update_params
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            chatroom_member: self
                .chatroom_member
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            elements: sys::ChatroomQueueElementList {
                data: inputs.list(
                    self.elements
                        .iter()
                        .map(|item| item.to_raw(inputs))
                        .collect(),
                ),
                len: self.elements.len(),
            },
            queue_change_type: i32::from(self.queue_change_type),
        }
    }
    pub(crate) unsafe fn from_raw(
        raw: &sys::ChatroomQueueNotificationAttachment,
        payload: String,
    ) -> Self {
        Self {
            raw: payload,
            r#type: ChatroomMessageNotificationType::from(raw.r#type),
            target_ids: slice(raw.target_ids.data, raw.target_ids.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
            target_nicks: slice(raw.target_nicks.data, raw.target_nicks.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
            target_tag: optional_text(raw.target_tag),
            operator_id: text(raw.operator_id),
            operator_nick: text(raw.operator_nick),
            notification_extension: optional_text(raw.notification_extension),
            tags: slice(raw.tags.data, raw.tags.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
            chatroom_update_params: raw
                .chatroom_update_params
                .as_ref()
                .map(|v| ChatroomUpdateParams::from_raw(v)),
            chatroom_member: raw
                .chatroom_member
                .as_ref()
                .map(|v| ChatroomMember::from_raw(v)),
            elements: slice(raw.elements.data, raw.elements.len)
                .iter()
                .map(|v| ChatroomQueueElement::from_raw(v))
                .collect(),
            queue_change_type: ChatroomQueueChangeType::from(raw.queue_change_type),
        }
    }
}
impl ChatroomChatBannedNotificationAttachment {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::ChatroomChatBannedNotificationAttachment {
        sys::ChatroomChatBannedNotificationAttachment {
            r#type: i32::from(self.r#type),
            target_ids: sys::StringList {
                data: inputs.list(
                    self.target_ids
                        .iter()
                        .map(|item| item.as_str().into())
                        .collect(),
                ),
                len: self.target_ids.len(),
            },
            target_nicks: sys::StringList {
                data: inputs.list(
                    self.target_nicks
                        .iter()
                        .map(|item| item.as_str().into())
                        .collect(),
                ),
                len: self.target_nicks.len(),
            },
            target_tag: optional_view(self.target_tag.as_deref()),
            operator_id: self.operator_id.as_str().into(),
            operator_nick: self.operator_nick.as_str().into(),
            notification_extension: optional_view(self.notification_extension.as_deref()),
            tags: sys::StringList {
                data: inputs.list(self.tags.iter().map(|item| item.as_str().into()).collect()),
                len: self.tags.len(),
            },
            chatroom_update_params: self
                .chatroom_update_params
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            chatroom_member: self
                .chatroom_member
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            chat_banned: u8::from(self.chat_banned),
            temp_chat_banned: u8::from(self.temp_chat_banned),
            temp_chat_banned_duration: self.temp_chat_banned_duration,
        }
    }
    pub(crate) unsafe fn from_raw(
        raw: &sys::ChatroomChatBannedNotificationAttachment,
        payload: String,
    ) -> Self {
        Self {
            raw: payload,
            r#type: ChatroomMessageNotificationType::from(raw.r#type),
            target_ids: slice(raw.target_ids.data, raw.target_ids.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
            target_nicks: slice(raw.target_nicks.data, raw.target_nicks.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
            target_tag: optional_text(raw.target_tag),
            operator_id: text(raw.operator_id),
            operator_nick: text(raw.operator_nick),
            notification_extension: optional_text(raw.notification_extension),
            tags: slice(raw.tags.data, raw.tags.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
            chatroom_update_params: raw
                .chatroom_update_params
                .as_ref()
                .map(|v| ChatroomUpdateParams::from_raw(v)),
            chatroom_member: raw
                .chatroom_member
                .as_ref()
                .map(|v| ChatroomMember::from_raw(v)),
            chat_banned: raw.chat_banned != 0,
            temp_chat_banned: raw.temp_chat_banned != 0,
            temp_chat_banned_duration: raw.temp_chat_banned_duration,
        }
    }
}
impl ChatroomMemberEnterNotificationAttachment {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::ChatroomMemberEnterNotificationAttachment {
        sys::ChatroomMemberEnterNotificationAttachment {
            r#type: i32::from(self.r#type),
            target_ids: sys::StringList {
                data: inputs.list(
                    self.target_ids
                        .iter()
                        .map(|item| item.as_str().into())
                        .collect(),
                ),
                len: self.target_ids.len(),
            },
            target_nicks: sys::StringList {
                data: inputs.list(
                    self.target_nicks
                        .iter()
                        .map(|item| item.as_str().into())
                        .collect(),
                ),
                len: self.target_nicks.len(),
            },
            target_tag: optional_view(self.target_tag.as_deref()),
            operator_id: self.operator_id.as_str().into(),
            operator_nick: self.operator_nick.as_str().into(),
            notification_extension: optional_view(self.notification_extension.as_deref()),
            tags: sys::StringList {
                data: inputs.list(self.tags.iter().map(|item| item.as_str().into()).collect()),
                len: self.tags.len(),
            },
            chatroom_update_params: self
                .chatroom_update_params
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            chatroom_member: self
                .chatroom_member
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            chat_banned: u8::from(self.chat_banned),
            temp_chat_banned: u8::from(self.temp_chat_banned),
            temp_chat_banned_duration: self.temp_chat_banned_duration,
        }
    }
    pub(crate) unsafe fn from_raw(
        raw: &sys::ChatroomMemberEnterNotificationAttachment,
        payload: String,
    ) -> Self {
        Self {
            raw: payload,
            r#type: ChatroomMessageNotificationType::from(raw.r#type),
            target_ids: slice(raw.target_ids.data, raw.target_ids.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
            target_nicks: slice(raw.target_nicks.data, raw.target_nicks.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
            target_tag: optional_text(raw.target_tag),
            operator_id: text(raw.operator_id),
            operator_nick: text(raw.operator_nick),
            notification_extension: optional_text(raw.notification_extension),
            tags: slice(raw.tags.data, raw.tags.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
            chatroom_update_params: raw
                .chatroom_update_params
                .as_ref()
                .map(|v| ChatroomUpdateParams::from_raw(v)),
            chatroom_member: raw
                .chatroom_member
                .as_ref()
                .map(|v| ChatroomMember::from_raw(v)),
            chat_banned: raw.chat_banned != 0,
            temp_chat_banned: raw.temp_chat_banned != 0,
            temp_chat_banned_duration: raw.temp_chat_banned_duration,
        }
    }
}
impl ChatroomMemberRoleUpdateAttachment {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::ChatroomMemberRoleUpdateAttachment {
        sys::ChatroomMemberRoleUpdateAttachment {
            r#type: i32::from(self.r#type),
            target_ids: sys::StringList {
                data: inputs.list(
                    self.target_ids
                        .iter()
                        .map(|item| item.as_str().into())
                        .collect(),
                ),
                len: self.target_ids.len(),
            },
            target_nicks: sys::StringList {
                data: inputs.list(
                    self.target_nicks
                        .iter()
                        .map(|item| item.as_str().into())
                        .collect(),
                ),
                len: self.target_nicks.len(),
            },
            target_tag: optional_view(self.target_tag.as_deref()),
            operator_id: self.operator_id.as_str().into(),
            operator_nick: self.operator_nick.as_str().into(),
            notification_extension: optional_view(self.notification_extension.as_deref()),
            tags: sys::StringList {
                data: inputs.list(self.tags.iter().map(|item| item.as_str().into()).collect()),
                len: self.tags.len(),
            },
            chatroom_update_params: self
                .chatroom_update_params
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            chatroom_member: self
                .chatroom_member
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            previous_role: i32::from(self.previous_role),
            current_member: self.current_member.to_raw(inputs),
        }
    }
    pub(crate) unsafe fn from_raw(
        raw: &sys::ChatroomMemberRoleUpdateAttachment,
        payload: String,
    ) -> Self {
        Self {
            raw: payload,
            r#type: ChatroomMessageNotificationType::from(raw.r#type),
            target_ids: slice(raw.target_ids.data, raw.target_ids.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
            target_nicks: slice(raw.target_nicks.data, raw.target_nicks.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
            target_tag: optional_text(raw.target_tag),
            operator_id: text(raw.operator_id),
            operator_nick: text(raw.operator_nick),
            notification_extension: optional_text(raw.notification_extension),
            tags: slice(raw.tags.data, raw.tags.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
            chatroom_update_params: raw
                .chatroom_update_params
                .as_ref()
                .map(|v| ChatroomUpdateParams::from_raw(v)),
            chatroom_member: raw
                .chatroom_member
                .as_ref()
                .map(|v| ChatroomMember::from_raw(v)),
            previous_role: ChatroomMemberRole::from(raw.previous_role),
            current_member: ChatroomMember::from_raw(&raw.current_member),
        }
    }
}
