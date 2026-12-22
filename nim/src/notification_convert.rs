use crate::*;
impl NotificationConfig {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::NotificationConfig {
        sys::NotificationConfig {
            offline_enabled: u8::from(self.offline_enabled),
            unread_enabled: u8::from(self.unread_enabled),
            client_notification_id: optional_view(self.client_notification_id.as_deref()),
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::NotificationConfig) -> Self {
        Self {
            offline_enabled: raw.offline_enabled != 0,
            unread_enabled: raw.unread_enabled != 0,
            client_notification_id: optional_text(raw.client_notification_id),
        }
    }
}
impl NotificationPushConfig {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::NotificationPushConfig {
        sys::NotificationPushConfig {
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
    pub(crate) unsafe fn from_raw(raw: &sys::NotificationPushConfig) -> Self {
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
impl NotificationAntispamConfig {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::NotificationAntispamConfig {
        sys::NotificationAntispamConfig {
            antispam_enabled: u8::from(self.antispam_enabled),
            antispam_custom_message: optional_view(self.antispam_custom_message.as_deref()),
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::NotificationAntispamConfig) -> Self {
        Self {
            antispam_enabled: raw.antispam_enabled != 0,
            antispam_custom_message: optional_text(raw.antispam_custom_message),
        }
    }
}
impl NotificationRouteConfig {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::NotificationRouteConfig {
        sys::NotificationRouteConfig {
            route_enabled: u8::from(self.route_enabled),
            route_environment: optional_view(self.route_environment.as_deref()),
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::NotificationRouteConfig) -> Self {
        Self {
            route_enabled: raw.route_enabled != 0,
            route_environment: optional_text(raw.route_environment),
        }
    }
}
impl SendCustomNotificationParams {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::SendCustomNotificationParams {
        sys::SendCustomNotificationParams {
            notification_config: self.notification_config.to_raw(inputs),
            push_config: self.push_config.to_raw(inputs),
            antispam_config: self.antispam_config.to_raw(inputs),
            route_config: self.route_config.to_raw(inputs),
        }
    }
}
impl CustomNotification {
    pub(crate) unsafe fn from_raw(raw: &sys::CustomNotification) -> Self {
        Self {
            sender_id: text(raw.sender_id),
            receiver_id: text(raw.receiver_id),
            conversation_type: ConversationType::from(raw.conversation_type),
            timestamp: raw.timestamp,
            content: text(raw.content),
            notification_config: NotificationConfig::from_raw(&raw.notification_config),
            push_config: NotificationPushConfig::from_raw(&raw.push_config),
            antispam_config: NotificationAntispamConfig::from_raw(&raw.antispam_config),
            route_config: NotificationRouteConfig::from_raw(&raw.route_config),
        }
    }
}
impl BroadcastNotification {
    pub(crate) unsafe fn from_raw(raw: &sys::BroadcastNotification) -> Self {
        Self {
            id: raw.id,
            sender_id: text(raw.sender_id),
            timestamp: raw.timestamp,
            content: text(raw.content),
        }
    }
}
