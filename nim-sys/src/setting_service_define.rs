use crate::*;

pub mod setting_event {
    pub const TEAM_MESSAGE_MUTE_MODE_CHANGED: i32 = 1;
    pub const P2P_MESSAGE_MUTE_MODE_CHANGED: i32 = 2;
    pub const PUSH_MOBILE_ON_DESKTOP_ONLINE: i32 = 3;
}

#[repr(C)]
pub struct StringTeamMessageMuteModeMapPair {
    pub key: StringView,
    pub value: i32,
}
#[repr(C)]
pub struct StringTeamMessageMuteModeMap {
    pub data: *const StringTeamMessageMuteModeMapPair,
    pub len: usize,
}
#[repr(C)]
#[derive(Default)]
pub struct DndConfig {
    pub show_detail: u8,
    pub dnd_on: u8,
    pub from_h: u32,
    pub from_m: u32,
    pub to_h: u32,
    pub to_m: u32,
}

#[repr(C)]
pub struct SettingListenerHandle {
    _private: [u8; 0],
}

#[repr(C)]
pub struct SettingListener {
    pub has_listener: Option<unsafe extern "C" fn(i32, *mut std::ffi::c_void) -> u8>,
    pub on_team_message_mute_mode_changed:
        Option<unsafe extern "C" fn(crate::StringView, i32, i32, *mut std::ffi::c_void)>,
    pub on_p2p_message_mute_mode_changed:
        Option<unsafe extern "C" fn(crate::StringView, i32, *mut std::ffi::c_void)>,
    pub on_push_mobile_on_desktop_online: Option<unsafe extern "C" fn(u8, *mut std::ffi::c_void)>,
    pub release: Option<unsafe extern "C" fn(*mut std::ffi::c_void)>,
    pub user_data: *mut std::ffi::c_void,
}
