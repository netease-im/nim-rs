use crate::*;
impl SignallingConfig {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::SignallingConfig {
        sys::SignallingConfig {
            offline_enabled: u8::from(self.offline_enabled),
            unread_enabled: u8::from(self.unread_enabled),
            self_uid: self
                .self_uid
                .as_ref()
                .map_or(std::ptr::null(), std::ptr::from_ref),
        }
    }
}
impl SignallingPushConfig {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::SignallingPushConfig {
        sys::SignallingPushConfig {
            push_enabled: u8::from(self.push_enabled),
            push_title: optional_view(self.push_title.as_deref()),
            push_content: optional_view(self.push_content.as_deref()),
            push_payload: optional_view(self.push_payload.as_deref()),
            push_nick_enabled: u8::from(self.push_nick_enabled),
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::SignallingPushConfig) -> Self {
        Self {
            push_enabled: raw.push_enabled != 0,
            push_title: optional_text(raw.push_title),
            push_content: optional_text(raw.push_content),
            push_payload: optional_text(raw.push_payload),
            push_nick_enabled: raw.push_nick_enabled != 0,
        }
    }
}
impl SignallingRtcConfig {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::SignallingRtcConfig {
        sys::SignallingRtcConfig {
            rtc_channel_name: optional_view(self.rtc_channel_name.as_deref()),
            rtc_token_ttl: self
                .rtc_token_ttl
                .as_ref()
                .map_or(std::ptr::null(), std::ptr::from_ref),
            rtc_params: optional_view(self.rtc_params.as_deref()),
        }
    }
}
impl SignallingCallParams {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::SignallingCallParams {
        sys::SignallingCallParams {
            callee_account_id: self.callee_account_id.as_str().into(),
            request_id: self.request_id.as_str().into(),
            channel_type: i32::from(self.channel_type),
            channel_name: optional_view(self.channel_name.as_deref()),
            channel_extension: optional_view(self.channel_extension.as_deref()),
            server_extension: optional_view(self.server_extension.as_deref()),
            signalling_config: self
                .signalling_config
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            push_config: self
                .push_config
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            rtc_config: self
                .rtc_config
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
        }
    }
}
impl SignallingChannelInfo {
    pub(crate) unsafe fn from_raw(raw: &sys::SignallingChannelInfo) -> Self {
        Self {
            channel_id: text(raw.channel_id),
            channel_type: SignallingChannelType::from(raw.channel_type),
            channel_name: optional_text(raw.channel_name),
            channel_extension: optional_text(raw.channel_extension),
            create_time: raw.create_time,
            expire_time: raw.expire_time,
            creator_account_id: text(raw.creator_account_id),
            channel_valid: raw.channel_valid != 0,
        }
    }
}
impl SignallingMember {
    pub(crate) unsafe fn from_raw(raw: &sys::SignallingMember) -> Self {
        Self {
            account_id: text(raw.account_id),
            uid: raw.uid,
            join_time: raw.join_time,
            expire_time: raw.expire_time,
            device_id: text(raw.device_id),
        }
    }
}
impl SignallingRoomInfo {
    pub(crate) unsafe fn from_raw(raw: &sys::SignallingRoomInfo) -> Self {
        Self {
            channel_info: SignallingChannelInfo::from_raw(&raw.channel_info),
            members: slice(raw.members.data, raw.members.len)
                .iter()
                .map(|v| SignallingMember::from_raw(v))
                .collect(),
        }
    }
}
impl SignallingRtcInfo {
    pub(crate) unsafe fn from_raw(raw: &sys::SignallingRtcInfo) -> Self {
        Self {
            rtc_token: optional_text(raw.rtc_token),
            rtc_token_ttl: raw.rtc_token_ttl.as_ref().map(|v| *v),
            rtc_params: optional_text(raw.rtc_params),
        }
    }
}
impl SignallingCallResult {
    pub(crate) unsafe fn from_raw(raw: &sys::SignallingCallResult) -> Self {
        Self {
            room_info: SignallingRoomInfo::from_raw(&raw.room_info),
            rtc_info: raw
                .rtc_info
                .as_ref()
                .map(|v| SignallingRtcInfo::from_raw(v)),
            call_status: raw.call_status,
        }
    }
}
impl SignallingCallSetupParams {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::SignallingCallSetupParams {
        sys::SignallingCallSetupParams {
            channel_id: self.channel_id.as_str().into(),
            caller_account_id: self.caller_account_id.as_str().into(),
            request_id: self.request_id.as_str().into(),
            server_extension: optional_view(self.server_extension.as_deref()),
            signalling_config: self
                .signalling_config
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            rtc_config: self
                .rtc_config
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
        }
    }
}
impl SignallingCallSetupResult {
    pub(crate) unsafe fn from_raw(raw: &sys::SignallingCallSetupResult) -> Self {
        Self {
            room_info: SignallingRoomInfo::from_raw(&raw.room_info),
            rtc_info: raw
                .rtc_info
                .as_ref()
                .map(|v| SignallingRtcInfo::from_raw(v)),
            call_status: raw.call_status.as_ref().map(|v| *v),
        }
    }
}
impl SignallingJoinParams {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::SignallingJoinParams {
        sys::SignallingJoinParams {
            channel_id: self.channel_id.as_str().into(),
            server_extension: optional_view(self.server_extension.as_deref()),
            signalling_config: self
                .signalling_config
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            rtc_config: self
                .rtc_config
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
        }
    }
}
impl SignallingJoinResult {
    pub(crate) unsafe fn from_raw(raw: &sys::SignallingJoinResult) -> Self {
        Self {
            room_info: SignallingRoomInfo::from_raw(&raw.room_info),
            rtc_info: raw
                .rtc_info
                .as_ref()
                .map(|v| SignallingRtcInfo::from_raw(v)),
        }
    }
}
impl SignallingInviteParams {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::SignallingInviteParams {
        sys::SignallingInviteParams {
            channel_id: self.channel_id.as_str().into(),
            invitee_account_id: self.invitee_account_id.as_str().into(),
            request_id: self.request_id.as_str().into(),
            server_extension: optional_view(self.server_extension.as_deref()),
            signalling_config: self
                .signalling_config
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            push_config: self
                .push_config
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
        }
    }
}
impl SignallingCancelInviteParams {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::SignallingCancelInviteParams {
        sys::SignallingCancelInviteParams {
            channel_id: self.channel_id.as_str().into(),
            invitee_account_id: self.invitee_account_id.as_str().into(),
            request_id: self.request_id.as_str().into(),
            server_extension: optional_view(self.server_extension.as_deref()),
            offline_enabled: u8::from(self.offline_enabled),
            push_config: self
                .push_config
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
        }
    }
}
impl SignallingRejectInviteParams {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::SignallingRejectInviteParams {
        sys::SignallingRejectInviteParams {
            channel_id: self.channel_id.as_str().into(),
            inviter_account_id: self.inviter_account_id.as_str().into(),
            request_id: self.request_id.as_str().into(),
            server_extension: optional_view(self.server_extension.as_deref()),
            offline_enabled: u8::from(self.offline_enabled),
        }
    }
}
impl SignallingAcceptInviteParams {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::SignallingAcceptInviteParams {
        sys::SignallingAcceptInviteParams {
            channel_id: self.channel_id.as_str().into(),
            inviter_account_id: self.inviter_account_id.as_str().into(),
            request_id: self.request_id.as_str().into(),
            server_extension: optional_view(self.server_extension.as_deref()),
            offline_enabled: u8::from(self.offline_enabled),
        }
    }
}
impl SignallingEvent {
    pub(crate) unsafe fn from_raw(raw: &sys::SignallingEvent) -> Self {
        Self {
            event_type: SignallingEventType::from(raw.event_type),
            channel_info: SignallingChannelInfo::from_raw(&raw.channel_info),
            operator_account_id: text(raw.operator_account_id),
            server_extension: optional_text(raw.server_extension),
            time: raw.time,
            invitee_account_id: optional_text(raw.invitee_account_id),
            inviter_account_id: optional_text(raw.inviter_account_id),
            request_id: text(raw.request_id),
            push_config: raw
                .push_config
                .as_ref()
                .map(|v| SignallingPushConfig::from_raw(v)),
            unread_enabled: raw.unread_enabled != 0,
            member: raw.member.as_ref().map(|v| SignallingMember::from_raw(v)),
        }
    }
}
