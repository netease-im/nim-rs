use crate::*;
impl AIModelConfig {
    pub(crate) unsafe fn from_raw(raw: &sys::AIModelConfig) -> Self {
        Self {
            model: text(raw.model),
            prompt: text(raw.prompt),
            prompt_keys: raw
                .prompt_keys
                .as_ref()
                .map(|v| slice(v.data, v.len).iter().map(|v| text(*v)).collect()),
            max_tokens: raw.max_tokens.as_ref().map(|v| *v),
            top_p: optional_text(raw.top_p),
            temperature: optional_text(raw.temperature),
        }
    }
}
impl AIUser {
    pub(crate) unsafe fn from_raw(raw: &sys::AIUser) -> Self {
        Self {
            account_id: text(raw.account_id),
            name: optional_text(raw.name),
            avatar: optional_text(raw.avatar),
            sign: optional_text(raw.sign),
            email: optional_text(raw.email),
            birthday: optional_text(raw.birthday),
            mobile: optional_text(raw.mobile),
            gender: raw.gender.as_ref().map(|v| *v),
            server_extension: optional_text(raw.server_extension),
            create_time: raw.create_time,
            update_time: raw.update_time,
            model_type: AIModelType::from(raw.model_type),
            ai_model_type: raw.ai_model_type,
            model_config: AIModelConfig::from_raw(&raw.model_config),
        }
    }
}
impl ProxyAICallAntispamConfig {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::ProxyAICallAntispamConfig {
        sys::ProxyAICallAntispamConfig {
            antispam_enabled: u8::from(self.antispam_enabled),
            antispam_business_id: optional_view(self.antispam_business_id.as_deref()),
        }
    }
}
impl ProxyAIModelCallParams {
    pub(crate) fn to_raw(
        &self,
        inputs: &Inputs,
        request_id: &str,
        streaming: bool,
    ) -> sys::ProxyAIModelCallParams {
        sys::ProxyAIModelCallParams {
            account_id: self.account_id.as_str().into(),
            request_id: request_id.into(),
            content: self.content.to_raw(inputs),
            messages: self.messages.as_ref().map_or(std::ptr::null(), |item| {
                inputs.keep(sys::AIModelCallMessageList {
                    data: inputs.list(item.iter().map(|item| item.to_raw(inputs)).collect()),
                    len: item.len(),
                })
            }),
            prompt_variables: optional_view(self.prompt_variables.as_deref()),
            model_config_params: self
                .model_config_params
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            antispam_config: self
                .antispam_config
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            ai_stream: u8::from(streaming),
        }
    }
}
impl AIModelStreamCallStopParams {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::AIModelStreamCallStopParams {
        sys::AIModelStreamCallStopParams {
            account_id: self.account_id.as_str().into(),
            request_id: self.request_id.as_str().into(),
        }
    }
}
impl CreateUserAIBotParams {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::CreateUserAIBotParams {
        sys::CreateUserAIBotParams {
            account_id: self.account_id.as_str().into(),
            name: self.name.as_str().into(),
            avatar: optional_view(self.avatar.as_deref()),
            sign: optional_view(self.sign.as_deref()),
            server_extension: optional_view(self.server_extension.as_deref()),
        }
    }
}
impl CreateUserAIBotResult {
    pub(crate) unsafe fn from_raw(raw: &sys::CreateUserAIBotResult) -> Self {
        Self {
            token: text(raw.token),
        }
    }
}
impl GetUserAIBotListParams {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::GetUserAIBotListParams {
        sys::GetUserAIBotListParams {
            page_token: optional_view(self.page_token.as_deref()),
            limit: self
                .limit
                .as_ref()
                .map_or(std::ptr::null(), std::ptr::from_ref),
        }
    }
}
impl UserAIBot {
    pub(crate) unsafe fn from_raw(raw: &sys::UserAIBot) -> Self {
        Self {
            account_id: text(raw.account_id),
            name: optional_text(raw.name),
            avatar: optional_text(raw.avatar),
            sign: optional_text(raw.sign),
            gender: raw.gender.as_ref().map(|v| *v),
            email: optional_text(raw.email),
            birthday: optional_text(raw.birthday),
            mobile: optional_text(raw.mobile),
            server_extension: optional_text(raw.server_extension),
            r#type: raw.r#type.as_ref().map(|v| *v),
            valid_flag: raw.valid_flag.as_ref().map(|v| *v),
            create_time: raw.create_time.as_ref().map(|v| *v),
            update_time: raw.update_time.as_ref().map(|v| *v),
            owner_id: optional_text(raw.owner_id),
            token: optional_text(raw.token),
        }
    }
}
impl GetUserAIBotListResult {
    pub(crate) unsafe fn from_raw(raw: &sys::GetUserAIBotListResult) -> Self {
        Self {
            bots: slice(raw.bots.data, raw.bots.len)
                .iter()
                .map(|v| UserAIBot::from_raw(v))
                .collect(),
            has_more: raw.has_more != 0,
            next_token: optional_text(raw.next_token),
        }
    }
}
impl GetUserAIBotParams {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::GetUserAIBotParams {
        sys::GetUserAIBotParams {
            account_id: self.account_id.as_str().into(),
        }
    }
}
impl UpdateUserAIBotParams {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::UpdateUserAIBotParams {
        sys::UpdateUserAIBotParams {
            account_id: self.account_id.as_str().into(),
            name: optional_view(self.name.as_deref()),
            avatar: optional_view(self.avatar.as_deref()),
            sign: optional_view(self.sign.as_deref()),
            server_extension: optional_view(self.server_extension.as_deref()),
        }
    }
}
impl DeleteUserAIBotParams {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::DeleteUserAIBotParams {
        sys::DeleteUserAIBotParams {
            account_id: self.account_id.as_str().into(),
        }
    }
}
impl RefreshUserAIBotTokenParams {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::RefreshUserAIBotTokenParams {
        sys::RefreshUserAIBotTokenParams {
            account_id: self.account_id.as_str().into(),
        }
    }
}
impl RefreshUserAIBotTokenResult {
    pub(crate) unsafe fn from_raw(raw: &sys::RefreshUserAIBotTokenResult) -> Self {
        Self {
            token: text(raw.token),
        }
    }
}
impl BindUserAIBotToQrCodeParams {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::BindUserAIBotToQrCodeParams {
        sys::BindUserAIBotToQrCodeParams {
            account_id: self.account_id.as_str().into(),
            token: self.token.as_str().into(),
            qr_code: self.qr_code.as_str().into(),
        }
    }
}
impl AIModelCallResult {
    pub(crate) unsafe fn from_raw(raw: &sys::AIModelCallResult) -> Self {
        Self {
            code: raw.code,
            account_id: text(raw.account_id),
            request_id: text(raw.request_id),
            content: raw
                .content
                .as_ref()
                .map(|v| AIModelCallContent::from_raw(v)),
            ai_rags: raw.ai_rags.as_ref().map(|v| {
                slice(v.data, v.len)
                    .iter()
                    .map(|v| AIRAGInfo::from_raw(v))
                    .collect()
            }),
            timestamp: raw.timestamp,
            ai_stream: raw.ai_stream != 0,
            ai_stream_status: AIModelStreamCallStatus::from(raw.ai_stream_status),
        }
    }
}
impl AIModelStreamCallChunk {
    pub(crate) unsafe fn from_raw(raw: &sys::AIModelStreamCallChunk) -> Self {
        Self {
            content: text(raw.content),
            chunk_time: raw.chunk_time,
            r#type: raw.r#type,
            index: raw.index,
        }
    }
}
impl AIModelStreamCallContent {
    pub(crate) unsafe fn from_raw(raw: &sys::AIModelStreamCallContent) -> Self {
        Self {
            msg: text(raw.msg),
            r#type: raw.r#type,
            last_chunk: AIModelStreamCallChunk::from_raw(&raw.last_chunk),
        }
    }
}
impl AIModelStreamCallResult {
    pub(crate) unsafe fn from_raw(raw: &sys::AIModelStreamCallResult) -> Self {
        Self {
            code: raw.code,
            account_id: text(raw.account_id),
            request_id: text(raw.request_id),
            content: raw
                .content
                .as_ref()
                .map(|v| AIModelStreamCallContent::from_raw(v)),
            ai_rags: raw.ai_rags.as_ref().map(|v| {
                slice(v.data, v.len)
                    .iter()
                    .map(|v| AIRAGInfo::from_raw(v))
                    .collect()
            }),
            timestamp: raw.timestamp,
        }
    }
}
