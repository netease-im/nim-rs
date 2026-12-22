use crate::*;
impl ConversationUpdate {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::ConversationUpdate {
        sys::ConversationUpdate {
            server_extension: optional_view(self.server_extension.as_deref()),
        }
    }
}
impl ConversationResult {
    pub(crate) unsafe fn from_raw(raw: &sys::ConversationResult) -> Self {
        Self {
            offset: raw.offset,
            finished: raw.finished != 0,
            conversation_list: slice(raw.conversation_list.data, raw.conversation_list.len)
                .iter()
                .map(|v| Conversation::from_raw(v))
                .collect(),
        }
    }
}
impl ConversationOption {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::ConversationOption {
        sys::ConversationOption {
            conversation_types: sys::ConversationTypeList {
                data: inputs.list(
                    self.conversation_types
                        .iter()
                        .map(|item| i32::from(*item))
                        .collect(),
                ),
                len: self.conversation_types.len(),
            },
            conversation_group_ids: self.conversation_group_ids.as_ref().map_or(
                std::ptr::null(),
                |item| {
                    inputs.keep(sys::StringList {
                        data: inputs.list(item.iter().map(|item| item.as_str().into()).collect()),
                        len: item.len(),
                    })
                },
            ),
            only_unread: u8::from(self.only_unread),
        }
    }
}
impl ConversationFilter {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::ConversationFilter {
        sys::ConversationFilter {
            conversation_types: sys::ConversationTypeSet {
                data: inputs.list(
                    self.conversation_types
                        .iter()
                        .map(|item| i32::from(*item))
                        .collect(),
                ),
                len: self.conversation_types.len(),
            },
            conversation_group_id: self.conversation_group_id.as_str().into(),
            ignore_muted: u8::from(self.ignore_muted),
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::ConversationFilter) -> Self {
        Self {
            conversation_types: slice(raw.conversation_types.data, raw.conversation_types.len)
                .iter()
                .map(|v| ConversationType::from(*v))
                .collect(),
            conversation_group_id: text(raw.conversation_group_id),
            ignore_muted: raw.ignore_muted != 0,
        }
    }
}
