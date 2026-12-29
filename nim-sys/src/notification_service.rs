use crate::*;
use std::ffi::c_void;
bridge_api! {
    pub fn nim_notification_service_add_notification_listener(
        listener: *const crate::NotificationListener,
        handle: *mut *mut crate::NotificationListenerHandle,
    ) -> crate::Error;
    pub fn nim_notification_service_remove_notification_listener(
        handle: *const crate::NotificationListenerHandle,
    ) -> crate::Error;
    pub fn nim_notification_service_release_notification_listener(
        handle: *mut crate::NotificationListenerHandle,
    );
    pub fn nim_notification_service_send_custom_notification(
        conversation_id: StringView,
        content: StringView,
        params: *const SendCustomNotificationParams,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
}
