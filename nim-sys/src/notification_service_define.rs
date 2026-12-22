use crate::*;

pub mod notification_event {
    pub const RECEIVE_CUSTOM_NOTIFICATIONS: i32 = 1;
    pub const RECEIVE_BROADCAST_NOTIFICATIONS: i32 = 2;
}

#[repr(C)]
pub struct NotificationConfig {
    pub offline_enabled: u8,
    pub unread_enabled: u8,
    pub client_notification_id: StringView,
}
#[repr(C)]
pub struct NotificationPushConfig {
    pub push_enabled: u8,
    pub push_nick_enabled: u8,
    pub push_content: StringView,
    pub push_payload: StringView,
    pub force_push: u8,
    pub force_push_content: StringView,
    pub force_push_account_ids: StringList,
}
#[repr(C)]
pub struct NotificationAntispamConfig {
    pub antispam_enabled: u8,
    pub antispam_custom_message: StringView,
}
#[repr(C)]
pub struct NotificationRouteConfig {
    pub route_enabled: u8,
    pub route_environment: StringView,
}
#[repr(C)]
pub struct SendCustomNotificationParams {
    pub notification_config: NotificationConfig,
    pub push_config: NotificationPushConfig,
    pub antispam_config: NotificationAntispamConfig,
    pub route_config: NotificationRouteConfig,
}
#[repr(C)]
pub struct CustomNotification {
    pub sender_id: StringView,
    pub receiver_id: StringView,
    pub conversation_type: i32,
    pub timestamp: u64,
    pub content: StringView,
    pub notification_config: NotificationConfig,
    pub push_config: NotificationPushConfig,
    pub antispam_config: NotificationAntispamConfig,
    pub route_config: NotificationRouteConfig,
}
#[repr(C)]
pub struct CustomNotificationList {
    pub data: *const CustomNotification,
    pub len: usize,
}
#[repr(C)]
pub struct BroadcastNotification {
    pub id: u64,
    pub sender_id: StringView,
    pub timestamp: u64,
    pub content: StringView,
}
#[repr(C)]
pub struct BroadcastNotificationList {
    pub data: *const BroadcastNotification,
    pub len: usize,
}

#[repr(C)]
pub struct NotificationListenerHandle {
    _private: [u8; 0],
}

#[repr(C)]
pub struct NotificationListener {
    pub has_listener: Option<unsafe extern "C" fn(i32, *mut std::ffi::c_void) -> u8>,
    pub on_receive_custom_notifications:
        Option<unsafe extern "C" fn(crate::CustomNotificationList, *mut std::ffi::c_void)>,
    pub on_receive_broadcast_notifications:
        Option<unsafe extern "C" fn(crate::BroadcastNotificationList, *mut std::ffi::c_void)>,
    pub release: Option<unsafe extern "C" fn(*mut std::ffi::c_void)>,
    pub user_data: *mut std::ffi::c_void,
}
