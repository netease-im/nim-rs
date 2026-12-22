use crate::*;
impl FriendAddParams {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::FriendAddParams {
        sys::FriendAddParams {
            add_mode: i32::from(self.add_mode),
            postscript: optional_view(self.postscript.as_deref()),
        }
    }
}
impl FriendDeleteParams {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::FriendDeleteParams {
        sys::FriendDeleteParams {
            delete_alias: u8::from(self.delete_alias),
        }
    }
}
impl FriendAddApplication {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::FriendAddApplication {
        sys::FriendAddApplication {
            server_id: self.server_id.as_str().into(),
            applicant_account_id: self.applicant_account_id.as_str().into(),
            recipient_account_id: self.recipient_account_id.as_str().into(),
            operator_account_id: self.operator_account_id.as_str().into(),
            postscript: optional_view(self.postscript.as_deref()),
            status: i32::from(self.status),
            timestamp: self.timestamp,
            update_timestamp: self.update_timestamp,
            read: u8::from(self.read),
            postscript_history: sys::PostscriptList {
                data: inputs.list(
                    self.postscript_history
                        .iter()
                        .map(|item| item.to_raw(inputs))
                        .collect(),
                ),
                len: self.postscript_history.len(),
            },
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::FriendAddApplication) -> Self {
        Self {
            server_id: text(raw.server_id),
            applicant_account_id: text(raw.applicant_account_id),
            recipient_account_id: text(raw.recipient_account_id),
            operator_account_id: text(raw.operator_account_id),
            postscript: optional_text(raw.postscript),
            status: FriendAddApplicationStatus::from(raw.status),
            timestamp: raw.timestamp,
            update_timestamp: raw.update_timestamp,
            read: raw.read != 0,
            postscript_history: slice(raw.postscript_history.data, raw.postscript_history.len)
                .iter()
                .map(|v| Postscript::from_raw(v))
                .collect(),
        }
    }
}
impl FriendSetParams {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::FriendSetParams {
        sys::FriendSetParams {
            alias: optional_view(self.alias.as_deref()),
            server_extension: optional_view(self.server_extension.as_deref()),
        }
    }
}
impl Friend {
    pub(crate) unsafe fn from_raw(raw: &sys::Friend) -> Self {
        Self {
            account_id: text(raw.account_id),
            alias: optional_text(raw.alias),
            server_extension: optional_text(raw.server_extension),
            customer_extension: optional_text(raw.customer_extension),
            create_time: raw.create_time.as_ref().map(|v| *v),
            update_time: raw.update_time.as_ref().map(|v| *v),
            user_profile: User::from_raw(&raw.user_profile),
            flag: raw.flag.as_ref().map(|v| *v),
            beflag: raw.beflag.as_ref().map(|v| *v),
        }
    }
}
impl FriendAddApplicationQueryOption {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::FriendAddApplicationQueryOption {
        sys::FriendAddApplicationQueryOption {
            offset: self.offset,
            limit: self.limit,
            status: sys::FriendAddApplicationStatusList {
                data: inputs.list(self.status.iter().map(|item| i32::from(*item)).collect()),
                len: self.status.len(),
            },
        }
    }
}
impl FriendAddApplicationResult {
    pub(crate) unsafe fn from_raw(raw: &sys::FriendAddApplicationResult) -> Self {
        Self {
            infos: slice(raw.infos.data, raw.infos.len)
                .iter()
                .map(|v| FriendAddApplication::from_raw(v))
                .collect(),
            offset: raw.offset,
            finished: raw.finished != 0,
        }
    }
}
impl FriendSearchOption {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::FriendSearchOption {
        sys::FriendSearchOption {
            keyword: self.keyword.as_str().into(),
            search_alias: u8::from(self.search_alias),
            search_account_id: u8::from(self.search_account_id),
        }
    }
}
impl FriendClearAddApplicationOption {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::FriendClearAddApplicationOption {
        sys::FriendClearAddApplicationOption {
            timestamp: self.timestamp,
            r#type: i32::from(self.r#type),
        }
    }
}
