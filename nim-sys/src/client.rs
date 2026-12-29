use crate::{Error, InitOption, StringView};

bridge_api! {
    #[preload("libnim.dylib")]
    pub fn nim_client_init(option: *const InitOption) -> Error;
    pub fn nim_client_update_app_key(key: StringView) -> Error;
    pub fn nim_client_uninit() -> Error;
}
