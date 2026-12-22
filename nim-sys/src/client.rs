use crate::{Error, InitOption, StringView};

extern "C" {
    pub fn nim_client_init(option: *const InitOption) -> Error;
    pub fn nim_client_update_app_key(key: StringView) -> Error;
    pub fn nim_client_uninit() -> Error;
}
