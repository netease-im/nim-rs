use crate::*;
impl LocalConversation {
    pub(crate) unsafe fn from_raw(raw: &sys::LocalConversation) -> Self {
        Self {
            conversation_id: text(raw.conversation_id),
            r#type: ConversationType::from(raw.r#type),
            name: optional_text(raw.name),
            avatar: optional_text(raw.avatar),
            mute: raw.mute != 0,
            stick_top: raw.stick_top != 0,
            local_extension: optional_text(raw.local_extension),
            last_message: raw.last_message.as_ref().map(|v| LastMessage::from_raw(v)),
            unread_count: raw.unread_count,
            sort_order: raw.sort_order,
            create_time: raw.create_time,
            update_time: raw.update_time,
        }
    }
}
impl LocalConversationResult {
    pub(crate) unsafe fn from_raw(raw: &sys::LocalConversationResult) -> Self {
        Self {
            offset: raw.offset,
            finished: raw.finished != 0,
            conversation_list: slice(raw.conversation_list.data, raw.conversation_list.len)
                .iter()
                .map(|v| LocalConversation::from_raw(v))
                .collect(),
        }
    }
}
impl LocalConversationOption {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::LocalConversationOption {
        sys::LocalConversationOption {
            conversation_types: sys::ConversationTypeList {
                data: inputs.list(
                    self.conversation_types
                        .iter()
                        .map(|item| i32::from(*item))
                        .collect(),
                ),
                len: self.conversation_types.len(),
            },
            only_unread: u8::from(self.only_unread),
        }
    }
}
impl LocalConversationFilter {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::LocalConversationFilter {
        sys::LocalConversationFilter {
            conversation_types: sys::ConversationTypeList {
                data: inputs.list(
                    self.conversation_types
                        .iter()
                        .map(|item| i32::from(*item))
                        .collect(),
                ),
                len: self.conversation_types.len(),
            },
            ignore_muted: u8::from(self.ignore_muted),
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::LocalConversationFilter) -> Self {
        Self {
            conversation_types: slice(raw.conversation_types.data, raw.conversation_types.len)
                .iter()
                .map(|v| ConversationType::from(*v))
                .collect(),
            ignore_muted: raw.ignore_muted != 0,
        }
    }
}
