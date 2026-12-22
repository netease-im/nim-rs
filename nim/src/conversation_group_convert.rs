use crate::*;
impl ConversationGroup {
    pub(crate) unsafe fn from_raw(raw: &sys::ConversationGroup) -> Self {
        Self {
            group_id: text(raw.group_id),
            name: text(raw.name),
            server_extension: optional_text(raw.server_extension),
            create_time: raw.create_time,
            update_time: raw.update_time,
        }
    }
}
impl ConversationGroupResult {
    pub(crate) unsafe fn from_raw(raw: &sys::ConversationGroupResult) -> Self {
        Self {
            group: ConversationGroup::from_raw(&raw.group),
            failed_list: slice(raw.failed_list.data, raw.failed_list.len)
                .iter()
                .map(|v| ConversationOperationResult::from_raw(v))
                .collect(),
        }
    }
}
