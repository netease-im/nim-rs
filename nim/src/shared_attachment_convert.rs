use crate::*;
impl MessageRefer {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::MessageRefer {
        sys::MessageRefer {
            sender_id: self.sender_id.as_str().into(),
            receiver_id: self.receiver_id.as_str().into(),
            message_client_id: self.message_client_id.as_str().into(),
            message_server_id: self.message_server_id.as_str().into(),
            conversation_type: i32::from(self.conversation_type),
            conversation_id: self.conversation_id.as_str().into(),
            create_time: self.create_time,
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::MessageRefer) -> Self {
        Self {
            sender_id: text(raw.sender_id),
            receiver_id: text(raw.receiver_id),
            message_client_id: text(raw.message_client_id),
            message_server_id: text(raw.message_server_id),
            conversation_type: ConversationType::from(raw.conversation_type),
            conversation_id: text(raw.conversation_id),
            create_time: raw.create_time,
        }
    }
}
// Each native tag must select the same detail type in both directions.
macro_rules! attachment_conversions {
    ($($kind:ident => $ty:ident,)+) => {
        $(impl From<$ty> for MessageAttachment {
            fn from(value: $ty) -> Self {
                Self::$kind(Box::new(value))
            }
        })+

        impl MessageAttachment {
            /// 借用附件报文。自定义附件可能为解析器返回的文本。此方法不会根据结构化字段重新生成报文。
            ///
            /// # 示例
            ///
            /// ```
            /// let attachment = nim::MessageAttachment::Custom("sticker".into());
            /// assert_eq!(attachment.raw(), "sticker");
            /// ```
            pub fn raw(&self) -> &str {
                match self {
                    Self::Universal(raw) | Self::Custom(raw) | Self::Unknown { raw, .. } => raw,
                    $(Self::$kind(item) => &item.raw,)+
                }
            }

            pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::MessageAttachment {
                use MessageAttachmentType as Kind;
                let (kind, detail) = match self {
                    Self::Universal(_) => (Kind::Universal, std::ptr::null()),
                    Self::Custom(_) => (Kind::Custom, std::ptr::null()),
                    Self::Unknown { kind, .. } => (Kind::Unrecognized(*kind), std::ptr::null()),
                    $(Self::$kind(item) => (Kind::$kind, inputs.keep(item.to_raw(inputs)).cast()),)+
                };
                sys::MessageAttachment {
                    raw: self.raw().into(),
                    attachment_type: kind.into(),
                    detail,
                }
            }

            pub(crate) unsafe fn from_raw(view: &sys::MessageAttachment) -> Self {
                use MessageAttachmentType as Kind;
                let raw = text(view.raw);
                match Kind::from(view.attachment_type) {
                    Kind::Universal => Self::Universal(raw),
                    Kind::Custom => Self::Custom(raw),
                    $(Kind::$kind if !view.detail.is_null() => {
                        $ty::from_raw(&*view.detail.cast(), raw).into()
                    },)+
                    _ => Self::Unknown { kind: view.attachment_type, raw },
                }
            }
        }
    };
}

attachment_conversions! {
    File => MessageFileAttachment,
    Image => MessageImageAttachment,
    Audio => MessageAudioAttachment,
    Video => MessageVideoAttachment,
    Location => MessageLocationAttachment,
    Call => MessageCallAttachment,
    TeamNotification => MessageTeamNotificationAttachment,
    ChatroomNotification => ChatroomNotificationAttachment,
    ChatroomMessageRevokeNotification => ChatroomMessageRevokeNotificationAttachment,
    ChatroomQueueNotification => ChatroomQueueNotificationAttachment,
    ChatroomChatBannedNotification => ChatroomChatBannedNotificationAttachment,
    ChatroomMemberEnterNotification => ChatroomMemberEnterNotificationAttachment,
    ChatroomMemberRoleUpdateNotification => ChatroomMemberRoleUpdateAttachment,
}
impl LastMessage {
    pub(crate) unsafe fn from_raw(raw: &sys::LastMessage) -> Self {
        Self {
            last_message_state: LastMessageState::from(raw.last_message_state),
            message_refer: raw
                .message_refer
                .as_ref()
                .map(|v| MessageRefer::from_raw(v)),
            message_type: raw.message_type.as_ref().map(|v| MessageType::from(*v)),
            sub_type: raw.sub_type.as_ref().map(|v| *v),
            sending_state: raw
                .sending_state
                .as_ref()
                .map(|v| MessageSendingState::from(*v)),
            text: text(raw.text),
            attachment: raw
                .attachment
                .as_ref()
                .map(|v| MessageAttachment::from_raw(v)),
            revoke_account_id: optional_text(raw.revoke_account_id),
            revoke_type: raw
                .revoke_type
                .as_ref()
                .map(|v| MessageRevokeType::from(*v)),
            sender_id: optional_text(raw.sender_id),
            sender_name: optional_text(raw.sender_name),
            server_extension: optional_text(raw.server_extension),
            callback_extension: optional_text(raw.callback_extension),
        }
    }
}
impl Conversation {
    pub(crate) unsafe fn from_raw(raw: &sys::Conversation) -> Self {
        Self {
            conversation_id: text(raw.conversation_id),
            r#type: ConversationType::from(raw.r#type),
            name: optional_text(raw.name),
            avatar: optional_text(raw.avatar),
            mute: raw.mute != 0,
            stick_top: raw.stick_top != 0,
            group_ids: slice(raw.group_ids.data, raw.group_ids.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
            local_extension: optional_text(raw.local_extension),
            server_extension: optional_text(raw.server_extension),
            last_message: raw.last_message.as_ref().map(|v| LastMessage::from_raw(v)),
            unread_count: raw.unread_count,
            sort_order: raw.sort_order,
            create_time: raw.create_time,
            update_time: raw.update_time,
            last_read_time: raw.last_read_time,
        }
    }
}
impl MessageFileAttachment {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::MessageFileAttachment {
        sys::MessageFileAttachment {
            size: self.size,
            md5: self.md5.as_str().into(),
            url: self.url.as_str().into(),
            name: self.name.as_str().into(),
            path: self.path.as_str().into(),
            ext: self.ext.as_str().into(),
            scene_name: self.scene_name.as_str().into(),
            upload_state: i32::from(self.upload_state),
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::MessageFileAttachment, payload: String) -> Self {
        Self {
            raw: payload,
            size: raw.size,
            md5: text(raw.md5),
            url: text(raw.url),
            name: text(raw.name),
            path: text(raw.path),
            ext: text(raw.ext),
            scene_name: text(raw.scene_name),
            upload_state: MessageAttachmentUploadState::from(raw.upload_state),
        }
    }
}
impl MessageImageAttachment {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::MessageImageAttachment {
        sys::MessageImageAttachment {
            size: self.size,
            md5: self.md5.as_str().into(),
            url: self.url.as_str().into(),
            name: self.name.as_str().into(),
            path: self.path.as_str().into(),
            ext: self.ext.as_str().into(),
            scene_name: self.scene_name.as_str().into(),
            upload_state: i32::from(self.upload_state),
            width: self.width,
            height: self.height,
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::MessageImageAttachment, payload: String) -> Self {
        Self {
            raw: payload,
            size: raw.size,
            md5: text(raw.md5),
            url: text(raw.url),
            name: text(raw.name),
            path: text(raw.path),
            ext: text(raw.ext),
            scene_name: text(raw.scene_name),
            upload_state: MessageAttachmentUploadState::from(raw.upload_state),
            width: raw.width,
            height: raw.height,
        }
    }
}
impl MessageAudioAttachment {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::MessageAudioAttachment {
        sys::MessageAudioAttachment {
            size: self.size,
            md5: self.md5.as_str().into(),
            url: self.url.as_str().into(),
            name: self.name.as_str().into(),
            path: self.path.as_str().into(),
            ext: self.ext.as_str().into(),
            scene_name: self.scene_name.as_str().into(),
            upload_state: i32::from(self.upload_state),
            duration: self.duration,
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::MessageAudioAttachment, payload: String) -> Self {
        Self {
            raw: payload,
            size: raw.size,
            md5: text(raw.md5),
            url: text(raw.url),
            name: text(raw.name),
            path: text(raw.path),
            ext: text(raw.ext),
            scene_name: text(raw.scene_name),
            upload_state: MessageAttachmentUploadState::from(raw.upload_state),
            duration: raw.duration,
        }
    }
}
impl MessageVideoAttachment {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::MessageVideoAttachment {
        sys::MessageVideoAttachment {
            size: self.size,
            md5: self.md5.as_str().into(),
            url: self.url.as_str().into(),
            name: self.name.as_str().into(),
            path: self.path.as_str().into(),
            ext: self.ext.as_str().into(),
            scene_name: self.scene_name.as_str().into(),
            upload_state: i32::from(self.upload_state),
            duration: self.duration,
            width: self.width,
            height: self.height,
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::MessageVideoAttachment, payload: String) -> Self {
        Self {
            raw: payload,
            size: raw.size,
            md5: text(raw.md5),
            url: text(raw.url),
            name: text(raw.name),
            path: text(raw.path),
            ext: text(raw.ext),
            scene_name: text(raw.scene_name),
            upload_state: MessageAttachmentUploadState::from(raw.upload_state),
            duration: raw.duration,
            width: raw.width,
            height: raw.height,
        }
    }
}
impl MessageLocationAttachment {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::MessageLocationAttachment {
        sys::MessageLocationAttachment {
            latitude: self.latitude,
            longitude: self.longitude,
            address: self.address.as_str().into(),
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::MessageLocationAttachment, payload: String) -> Self {
        Self {
            raw: payload,
            latitude: raw.latitude,
            longitude: raw.longitude,
            address: text(raw.address),
        }
    }
}
impl MessageCallDuration {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::MessageCallDuration {
        sys::MessageCallDuration {
            account_id: self.account_id.as_str().into(),
            duration: self.duration,
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::MessageCallDuration) -> Self {
        Self {
            account_id: text(raw.account_id),
            duration: raw.duration,
        }
    }
}
impl MessageCallAttachment {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::MessageCallAttachment {
        sys::MessageCallAttachment {
            r#type: self.r#type,
            channel_id: self.channel_id.as_str().into(),
            status: self.status,
            durations: sys::MessageCallDurationList {
                data: inputs.list(
                    self.durations
                        .iter()
                        .map(|item| item.to_raw(inputs))
                        .collect(),
                ),
                len: self.durations.len(),
            },
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::MessageCallAttachment, payload: String) -> Self {
        Self {
            raw: payload,
            r#type: raw.r#type,
            channel_id: text(raw.channel_id),
            status: raw.status,
            durations: slice(raw.durations.data, raw.durations.len)
                .iter()
                .map(|v| MessageCallDuration::from_raw(v))
                .collect(),
        }
    }
}
impl UpdatedTeamInfo {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::UpdatedTeamInfo {
        sys::UpdatedTeamInfo {
            name: optional_view(self.name.as_deref()),
            member_limit: self
                .member_limit
                .as_ref()
                .map_or(std::ptr::null(), std::ptr::from_ref),
            intro: optional_view(self.intro.as_deref()),
            announcement: optional_view(self.announcement.as_deref()),
            avatar: optional_view(self.avatar.as_deref()),
            server_extension: optional_view(self.server_extension.as_deref()),
            join_mode: self
                .join_mode
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(i32::from(*item))),
            agree_mode: self
                .agree_mode
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(i32::from(*item))),
            invite_mode: self
                .invite_mode
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(i32::from(*item))),
            update_info_mode: self
                .update_info_mode
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(i32::from(*item))),
            update_extension_mode: self
                .update_extension_mode
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(i32::from(*item))),
            chat_banned_mode: self
                .chat_banned_mode
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(i32::from(*item))),
            customer_extension: optional_view(self.customer_extension.as_deref()),
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::UpdatedTeamInfo) -> Self {
        Self {
            name: optional_text(raw.name),
            member_limit: raw.member_limit.as_ref().map(|v| *v),
            intro: optional_text(raw.intro),
            announcement: optional_text(raw.announcement),
            avatar: optional_text(raw.avatar),
            server_extension: optional_text(raw.server_extension),
            join_mode: raw.join_mode.as_ref().map(|v| TeamJoinMode::from(*v)),
            agree_mode: raw.agree_mode.as_ref().map(|v| TeamAgreeMode::from(*v)),
            invite_mode: raw.invite_mode.as_ref().map(|v| TeamInviteMode::from(*v)),
            update_info_mode: raw
                .update_info_mode
                .as_ref()
                .map(|v| TeamUpdateInfoMode::from(*v)),
            update_extension_mode: raw
                .update_extension_mode
                .as_ref()
                .map(|v| TeamUpdateExtensionMode::from(*v)),
            chat_banned_mode: raw
                .chat_banned_mode
                .as_ref()
                .map(|v| TeamChatBannedMode::from(*v)),
            customer_extension: optional_text(raw.customer_extension),
        }
    }
}
impl MessageTeamNotificationAttachment {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::MessageTeamNotificationAttachment {
        sys::MessageTeamNotificationAttachment {
            r#type: i32::from(self.r#type),
            server_extension: optional_view(self.server_extension.as_deref()),
            target_ids: sys::StringList {
                data: inputs.list(
                    self.target_ids
                        .iter()
                        .map(|item| item.as_str().into())
                        .collect(),
                ),
                len: self.target_ids.len(),
            },
            chat_banned: u8::from(self.chat_banned),
            updated_team_info: self
                .updated_team_info
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
        }
    }
    pub(crate) unsafe fn from_raw(
        raw: &sys::MessageTeamNotificationAttachment,
        payload: String,
    ) -> Self {
        Self {
            raw: payload,
            r#type: MessageNotificationType::from(raw.r#type),
            server_extension: optional_text(raw.server_extension),
            target_ids: slice(raw.target_ids.data, raw.target_ids.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
            chat_banned: raw.chat_banned != 0,
            updated_team_info: raw
                .updated_team_info
                .as_ref()
                .map(|v| UpdatedTeamInfo::from_raw(v)),
        }
    }
}
