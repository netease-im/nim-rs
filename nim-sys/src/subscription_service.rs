use crate::{
    CustomUserStatusParams, StringList, SubscribeUserStatusOption, UnsubscribeUserStatusOption,
};
use std::ffi::c_void;

bridge_api! {
    pub fn nim_subscription_service_add_subscribe_listener(
        listener: *const crate::SubscribeListener,
        handle: *mut *mut crate::SubscribeListenerHandle,
    ) -> crate::Error;
    pub fn nim_subscription_service_remove_subscribe_listener(
        handle: *const crate::SubscribeListenerHandle,
    ) -> crate::Error;
    pub fn nim_subscription_service_release_subscribe_listener(
        handle: *mut crate::SubscribeListenerHandle,
    );
    pub fn nim_subscription_service_subscribe_user_status(
        option: *const SubscribeUserStatusOption,
        success: Option<unsafe extern "C" fn(crate::StringList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_subscription_service_unsubscribe_user_status(
        option: *const UnsubscribeUserStatusOption,
        success: Option<unsafe extern "C" fn(crate::StringList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_subscription_service_publish_custom_user_status(
        params: *const CustomUserStatusParams,
        success: Option<
            unsafe extern "C" fn(*const crate::CustomUserStatusPublishResult, *mut c_void),
        >,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_subscription_service_query_user_status_subscriptions(
        account_ids: StringList,
        success: Option<
            unsafe extern "C" fn(*const crate::UserStatusSubscribeResult, usize, *mut c_void),
        >,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
}
