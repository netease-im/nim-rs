use crate::*;
impl UserUpdateParams {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::UserUpdateParams {
        sys::UserUpdateParams {
            name: optional_view(self.name.as_deref()),
            avatar: optional_view(self.avatar.as_deref()),
            sign: optional_view(self.sign.as_deref()),
            email: optional_view(self.email.as_deref()),
            birthday: optional_view(self.birthday.as_deref()),
            mobile: optional_view(self.mobile.as_deref()),
            gender: self
                .gender
                .as_ref()
                .map_or(std::ptr::null(), std::ptr::from_ref),
            server_extension: optional_view(self.server_extension.as_deref()),
        }
    }
}
impl UserSearchOption {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::UserSearchOption {
        sys::UserSearchOption {
            keyword: self.keyword.as_str().into(),
            search_name: u8::from(self.search_name),
            search_account_id: u8::from(self.search_account_id),
            search_mobile: u8::from(self.search_mobile),
        }
    }
}
