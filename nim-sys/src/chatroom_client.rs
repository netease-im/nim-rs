use crate::InitOption;
use std::ffi::c_void;

bridge_api! {
    #[preload("libnim_chatroom.dylib")]
    pub fn nim_chatroom_client_init(option: *const InitOption) -> crate::Error;
    pub fn nim_chatroom_client_uninit() -> crate::Error;
    pub fn nim_chatroom_client_new_instance(result: *mut u32) -> crate::Error;
    pub fn nim_chatroom_client_destroy_instance(instance_id: u32) -> crate::Error;
    pub fn nim_chatroom_client_get_instance(instance_id: u32, result: *mut u8) -> crate::Error;
    pub fn nim_chatroom_client_get_instance_list(
        callback: Option<unsafe extern "C" fn(u32, *mut c_void)>,
        user_data: *mut c_void,
    ) -> crate::Error;
    pub fn nim_chatroom_client_destroy_all() -> crate::Error;
}
