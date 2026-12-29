use crate::*;
use std::ffi::c_void;
bridge_api! {
    pub fn nim_setting_service_add_setting_listener(
        listener: *const crate::SettingListener,
        handle: *mut *mut crate::SettingListenerHandle,
    ) -> crate::Error;
    pub fn nim_setting_service_remove_setting_listener(
        handle: *const crate::SettingListenerHandle,
    ) -> crate::Error;
    pub fn nim_setting_service_release_setting_listener(handle: *mut crate::SettingListenerHandle);
    pub fn nim_setting_service_get_conversation_mute_status(
        conversation_id: StringView,
        result: *mut u8,
    ) -> crate::Error;
    pub fn nim_setting_service_set_team_message_mute_mode(
        team_id: StringView,
        team_type: i32,
        mute_mode: i32,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_setting_service_get_all_team_message_mute_mode(
        team_type: i32,
        success: Option<
            unsafe extern "C" fn(*const crate::StringTeamMessageMuteModeMap, *mut c_void),
        >,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_setting_service_get_team_message_mute_mode(
        team_id: StringView,
        team_type: i32,
        result: *mut i32,
    ) -> crate::Error;
    pub fn nim_setting_service_set_p2p_message_mute_mode(
        account_id: StringView,
        mute_mode: i32,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_setting_service_get_p2p_message_mute_mode(
        account_id: StringView,
        result: *mut i32,
    ) -> crate::Error;
    pub fn nim_setting_service_get_p2p_message_mute_list(
        success: Option<unsafe extern "C" fn(crate::StringList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_setting_service_set_push_mobile_on_desktop_online(
        need: u8,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_setting_service_get_push_mobile_on_desktop_online(
        success: Option<unsafe extern "C" fn(u8, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_setting_service_set_dnd_config(
        config: *const DndConfig,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_setting_service_get_dnd_config(result: *mut DndConfig) -> crate::Error;
}
