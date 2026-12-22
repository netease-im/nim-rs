use crate::*;
impl Topic {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::Topic {
        sys::Topic {
            topic_id: self.topic_id.as_str().into(),
            conversation_id: self.conversation_id.as_str().into(),
            topic_name: self.topic_name.as_str().into(),
            server_extension: optional_view(self.server_extension.as_deref()),
            client_extension: optional_view(self.client_extension.as_deref()),
            create_time: self.create_time,
            update_time: self.update_time,
            message_client_id: self.message_client_id.as_str().into(),
            message_server_id: self.message_server_id.as_str().into(),
            message_time: self.message_time,
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::Topic) -> Self {
        Self {
            topic_id: text(raw.topic_id),
            conversation_id: text(raw.conversation_id),
            topic_name: text(raw.topic_name),
            server_extension: optional_text(raw.server_extension),
            client_extension: optional_text(raw.client_extension),
            create_time: raw.create_time,
            update_time: raw.update_time,
            message_client_id: text(raw.message_client_id),
            message_server_id: text(raw.message_server_id),
            message_time: raw.message_time,
        }
    }
}
impl RemoveTopicsParams {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::RemoveTopicsParams {
        sys::RemoveTopicsParams {
            topic_list: sys::TopicList {
                data: inputs.list(
                    self.topic_list
                        .iter()
                        .map(|item| item.to_raw(inputs))
                        .collect(),
                ),
                len: self.topic_list.len(),
            },
        }
    }
}
impl UpdateTopicParams {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::UpdateTopicParams {
        sys::UpdateTopicParams {
            topic: self.topic.to_raw(inputs),
            topic_name: optional_view(self.topic_name.as_deref()),
            server_extension: optional_view(self.server_extension.as_deref()),
        }
    }
}
impl CreateTopicParams {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::CreateTopicParams {
        sys::CreateTopicParams {
            topic_name: optional_view(self.topic_name.as_deref()),
            server_extension: optional_view(self.server_extension.as_deref()),
            client_extension: optional_view(self.client_extension.as_deref()),
        }
    }
}
impl SendTopicMessageParams {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::SendTopicMessageParams {
        sys::SendTopicMessageParams {
            send_message_params: self.send_message_params.to_raw(inputs),
            create_topic_params: self
                .create_topic_params
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
        }
    }
}
impl TopicListOption {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::TopicListOption {
        sys::TopicListOption {
            conversation_id: self.conversation_id.as_str().into(),
            begin_time: self.begin_time,
            end_time: self.end_time,
            next_token: self.next_token.as_str().into(),
            anchor_time: self.anchor_time,
            limit: self.limit,
            direction: i32::from(self.direction),
        }
    }
}
impl TopicListResult {
    pub(crate) unsafe fn from_raw(raw: &sys::TopicListResult) -> Self {
        Self {
            topic_list: slice(raw.topic_list.data, raw.topic_list.len)
                .iter()
                .map(|v| Topic::from_raw(v))
                .collect(),
            next_token: text(raw.next_token),
            has_more: raw.has_more != 0,
            anchor_time: raw.anchor_time,
        }
    }
}
impl TopicMessageListOption {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::TopicMessageListOption {
        sys::TopicMessageListOption {
            topic: self.topic.to_raw(inputs),
            begin_time: self.begin_time,
            end_time: self.end_time,
            anchor_message: self
                .anchor_message
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
            limit: self.limit,
            direction: i32::from(self.direction),
            sort_order: i32::from(self.sort_order),
        }
    }
}
impl TopicMessageListResult {
    pub(crate) unsafe fn from_raw(raw: &sys::TopicMessageListResult) -> Self {
        Self {
            reply_list: slice(raw.reply_list.data, raw.reply_list.len)
                .iter()
                .map(|v| Message::from_raw(v))
                .collect(),
            has_more: raw.has_more != 0,
            anchor_message: raw.anchor_message.as_ref().map(|v| Message::from_raw(v)),
        }
    }
}
