use crate::*;
impl ChatroomLoginOption {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::ChatroomLoginOption {
        sys::ChatroomLoginOption {
            auth_type: self.auth_type as i32,
            token_provider: chatroom_provider::credential(&self.token_provider, inputs),
            login_extension_provider: chatroom_provider::credential(
                &self.login_extension_provider,
                inputs,
            ),
            route_config: self.route_config.raw(),
        }
    }
}
impl ChatroomTagConfig {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::ChatroomTagConfig {
        sys::ChatroomTagConfig {
            tags: sys::StringList {
                data: inputs.list(self.tags.iter().map(|item| item.as_str().into()).collect()),
                len: self.tags.len(),
            },
            notify_target_tags: self.notify_target_tags.as_str().into(),
        }
    }
}
impl ChatroomEnterParams {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::ChatroomEnterParams {
        sys::ChatroomEnterParams {
            account_id: self.account_id.as_str().into(),
            token: self.token.as_str().into(),
            room_nick: optional_view(self.room_nick.as_deref()),
            room_avatar: optional_view(self.room_avatar.as_deref()),
            timeout: self.timeout,
            login_option: self.login_option.to_raw(inputs),
            anonymous_mode: u8::from(self.anonymous_mode),
            link_provider: chatroom_provider::links(&self.link_provider, inputs),
            server_extension: optional_view(self.server_extension.as_deref()),
            notification_extension: optional_view(self.notification_extension.as_deref()),
            tag_config: self.tag_config.to_raw(inputs),
            location_config: self
                .location_config
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            antispam_config: self.antispam_config.to_raw(inputs),
        }
    }
}
impl ChatroomEnterResult {
    pub(crate) unsafe fn from_raw(raw: &sys::ChatroomEnterResult) -> Self {
        Self {
            chatroom: ChatroomInfo::from_raw(&raw.chatroom),
            self_member: ChatroomMember::from_raw(&raw.self_member),
        }
    }
}
impl ChatroomKickedInfo {
    pub(crate) unsafe fn from_raw(raw: &sys::ChatroomKickedInfo) -> Self {
        Self {
            kicked_reason: ChatroomKickedReason::from(raw.kicked_reason),
            server_extension: text(raw.server_extension),
        }
    }
}
