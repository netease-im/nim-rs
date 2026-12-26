use crate::*;
impl CreateTeamParams {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::CreateTeamParams {
        sys::CreateTeamParams {
            name: self.name.as_str().into(),
            team_type: i32::from(self.team_type),
            member_limit: self
                .member_limit
                .as_ref()
                .map_or(std::ptr::null(), std::ptr::from_ref),
            intro: optional_view(self.intro.as_deref()),
            announcement: optional_view(self.announcement.as_deref()),
            avatar: optional_view(self.avatar.as_deref()),
            server_extension: optional_view(self.server_extension.as_deref()),
            join_mode: i32::from(self.join_mode),
            agree_mode: i32::from(self.agree_mode),
            invite_mode: i32::from(self.invite_mode),
            update_info_mode: i32::from(self.update_info_mode),
            update_extension_mode: i32::from(self.update_extension_mode),
            chat_banned_mode: i32::from(self.chat_banned_mode),
        }
    }
}
impl Team {
    pub(crate) unsafe fn from_raw(raw: &sys::Team) -> Self {
        Self {
            team_id: text(raw.team_id),
            team_type: TeamType::from(raw.team_type),
            name: text(raw.name),
            owner_account_id: text(raw.owner_account_id),
            member_limit: raw.member_limit,
            member_count: raw.member_count,
            create_time: raw.create_time,
            update_time: raw.update_time,
            intro: optional_text(raw.intro),
            announcement: optional_text(raw.announcement),
            avatar: optional_text(raw.avatar),
            server_extension: optional_text(raw.server_extension),
            customer_extension: optional_text(raw.customer_extension),
            join_mode: TeamJoinMode::from(raw.join_mode),
            agree_mode: TeamAgreeMode::from(raw.agree_mode),
            invite_mode: TeamInviteMode::from(raw.invite_mode),
            update_info_mode: TeamUpdateInfoMode::from(raw.update_info_mode),
            update_extension_mode: TeamUpdateExtensionMode::from(raw.update_extension_mode),
            chat_banned_mode: TeamChatBannedMode::from(raw.chat_banned_mode),
            is_valid_team: raw.is_valid_team != 0,
            is_team_effective: raw.is_team_effective != 0,
            is_discussion: raw.is_discussion != 0,
            bits: raw.bits,
            team_member_time: raw.team_member_time.as_ref().map(|v| *v),
        }
    }
}
impl CreateTeamResult {
    pub(crate) unsafe fn from_raw(raw: &sys::CreateTeamResult) -> Self {
        Self {
            team: Team::from_raw(&raw.team),
            failed_list: slice(raw.failed_list.data, raw.failed_list.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
        }
    }
}
impl UpdateTeamInfoParams {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::UpdateTeamInfoParams {
        sys::UpdateTeamInfoParams {
            name: optional_view(self.name.as_deref()),
            member_limit: self
                .member_limit
                .as_ref()
                .map_or(std::ptr::null(), std::ptr::from_ref),
            intro: optional_view(self.intro.as_deref()),
            announcement: optional_view(self.announcement.as_deref()),
            avatar: optional_view(self.avatar.as_deref()),
            server_extension: optional_view(self.server_extension.as_deref()),
            join_mode: self
                .join_mode
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(i32::from(*item))),
            agree_mode: self
                .agree_mode
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(i32::from(*item))),
            invite_mode: self
                .invite_mode
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(i32::from(*item))),
            update_info_mode: self
                .update_info_mode
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(i32::from(*item))),
            update_extension_mode: self
                .update_extension_mode
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(i32::from(*item))),
        }
    }
}
impl TeamInviteParams {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::TeamInviteParams {
        sys::TeamInviteParams {
            invitee_account_ids: sys::StringList {
                data: inputs.list(
                    self.invitee_account_ids
                        .iter()
                        .map(|item| item.as_str().into())
                        .collect(),
                ),
                len: self.invitee_account_ids.len(),
            },
            postscript: optional_view(self.postscript.as_deref()),
            server_extension: optional_view(self.server_extension.as_deref()),
        }
    }
}
impl TeamJoinActionParams {
    pub(crate) fn to_raw(&self) -> sys::TeamJoinActionParams {
        sys::TeamJoinActionParams {
            postscript: optional_view(self.postscript.as_deref()),
            server_extension: optional_view(self.server_extension.as_deref()),
        }
    }
}
impl TeamJoinActionInfo {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::TeamJoinActionInfo {
        sys::TeamJoinActionInfo {
            action_type: i32::from(self.action_type),
            team_id: self.team_id.as_str().into(),
            team_type: i32::from(self.team_type),
            operator_account_id: self.operator_account_id.as_str().into(),
            postscript: optional_view(self.postscript.as_deref()),
            timestamp: self.timestamp,
            action_status: i32::from(self.action_status),
            server_extension: optional_view(self.server_extension.as_deref()),
            read: u8::from(self.read),
            from_account_id: self.from_account_id.as_str().into(),
            target_account_id: self.target_account_id.as_str().into(),
            server_id: self.server_id.as_str().into(),
            update_timestamp: self.update_timestamp,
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
    pub(crate) unsafe fn from_raw(raw: &sys::TeamJoinActionInfo) -> Self {
        Self {
            action_type: TeamJoinActionType::from(raw.action_type),
            team_id: text(raw.team_id),
            team_type: TeamType::from(raw.team_type),
            operator_account_id: text(raw.operator_account_id),
            postscript: optional_text(raw.postscript),
            timestamp: raw.timestamp,
            action_status: TeamJoinActionStatus::from(raw.action_status),
            server_extension: optional_text(raw.server_extension),
            read: raw.read != 0,
            from_account_id: text(raw.from_account_id),
            target_account_id: text(raw.target_account_id),
            server_id: text(raw.server_id),
            update_timestamp: raw.update_timestamp,
            postscript_history: slice(raw.postscript_history.data, raw.postscript_history.len)
                .iter()
                .map(|v| Postscript::from_raw(v))
                .collect(),
        }
    }
}
impl UpdateSelfMemberInfoParams {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::UpdateSelfMemberInfoParams {
        sys::UpdateSelfMemberInfoParams {
            team_nick: optional_view(self.team_nick.as_deref()),
            server_extension: optional_view(self.server_extension.as_deref()),
            antispam_config: self
                .antispam_config
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
        }
    }
}
impl UpdateMemberNickParams {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::UpdateMemberNickParams {
        sys::UpdateMemberNickParams {
            account_id: self.account_id.as_str().into(),
            team_nick: self.team_nick.as_str().into(),
            antispam_config: self
                .antispam_config
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
        }
    }
}
impl TeamMemberQueryOption {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::TeamMemberQueryOption {
        sys::TeamMemberQueryOption {
            role_query_type: i32::from(self.role_query_type),
            only_chat_banned: u8::from(self.only_chat_banned),
            direction: i32::from(self.direction),
            next_token: self.next_token.as_str().into(),
            limit: self.limit,
        }
    }
}
impl TeamMember {
    pub(crate) unsafe fn from_raw(raw: &sys::TeamMember) -> Self {
        Self {
            team_id: text(raw.team_id),
            team_type: TeamType::from(raw.team_type),
            account_id: text(raw.account_id),
            member_role: raw.member_role.as_ref().map(|v| TeamMemberRole::from(*v)),
            team_nick: optional_text(raw.team_nick),
            server_extension: optional_text(raw.server_extension),
            join_time: raw.join_time.as_ref().map(|v| *v),
            update_time: raw.update_time.as_ref().map(|v| *v),
            invitor_account_id: optional_text(raw.invitor_account_id),
            in_team: raw.in_team != 0,
            chat_banned: raw.chat_banned != 0,
            follow_account_ids: slice(raw.follow_account_ids.data, raw.follow_account_ids.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
            bits: raw.bits.as_ref().map(|v| *v),
        }
    }
}
impl TeamMemberListResult {
    pub(crate) unsafe fn from_raw(raw: &sys::TeamMemberListResult) -> Self {
        Self {
            finished: raw.finished != 0,
            next_token: text(raw.next_token),
            member_list: slice(raw.member_list.data, raw.member_list.len)
                .iter()
                .map(|v| TeamMember::from_raw(v))
                .collect(),
        }
    }
}
impl TeamJoinActionInfoQueryOption {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::TeamJoinActionInfoQueryOption {
        sys::TeamJoinActionInfoQueryOption {
            types: sys::TeamJoinActionTypeList {
                data: inputs.list(self.types.iter().map(|item| i32::from(*item)).collect()),
                len: self.types.len(),
            },
            offset: self.offset,
            limit: self.limit,
            status: sys::TeamJoinActionStatusList {
                data: inputs.list(self.status.iter().map(|item| i32::from(*item)).collect()),
                len: self.status.len(),
            },
        }
    }
}
impl TeamJoinActionInfoResult {
    pub(crate) unsafe fn from_raw(raw: &sys::TeamJoinActionInfoResult) -> Self {
        Self {
            infos: slice(raw.infos.data, raw.infos.len)
                .iter()
                .map(|v| TeamJoinActionInfo::from_raw(v))
                .collect(),
            offset: raw.offset,
            finished: raw.finished != 0,
        }
    }
}
impl TeamSearchParams {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::TeamSearchParams {
        sys::TeamSearchParams {
            keyword_list: sys::StringList {
                data: inputs.list(
                    self.keyword_list
                        .iter()
                        .map(|item| item.as_str().into())
                        .collect(),
                ),
                len: self.keyword_list.len(),
            },
            keyword_match_type: self
                .keyword_match_type
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(i32::from(*item))),
            team_types: self.team_types.as_ref().map_or(std::ptr::null(), |item| {
                inputs.keep(sys::TeamTypeList {
                    data: inputs.list(item.iter().map(|item| i32::from(*item)).collect()),
                    len: item.len(),
                })
            }),
            limit: self
                .limit
                .as_ref()
                .map_or(std::ptr::null(), std::ptr::from_ref),
            next_token: optional_view(self.next_token.as_deref()),
        }
    }
}
impl TeamMemberSearchOption {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::TeamMemberSearchOption {
        sys::TeamMemberSearchOption {
            keyword: self.keyword.as_str().into(),
            team_type: i32::from(self.team_type),
            team_id: optional_view(self.team_id.as_deref()),
            search_account_id: u8::from(self.search_account_id),
            next_token: self.next_token.as_str().into(),
            order: i32::from(self.order),
            limit: self.limit,
        }
    }
}
impl TeamRefer {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::TeamRefer {
        sys::TeamRefer {
            team_id: self.team_id.as_str().into(),
            team_type: i32::from(self.team_type),
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::TeamRefer) -> Self {
        Self {
            team_id: text(raw.team_id),
            team_type: TeamType::from(raw.team_type),
        }
    }
}
impl SearchTeamMemberParams {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::SearchTeamMemberParams {
        sys::SearchTeamMemberParams {
            keyword_list: sys::StringList {
                data: inputs.list(
                    self.keyword_list
                        .iter()
                        .map(|item| item.as_str().into())
                        .collect(),
                ),
                len: self.keyword_list.len(),
            },
            keyword_match_type: self
                .keyword_match_type
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(i32::from(*item))),
            team_refers: self.team_refers.as_ref().map_or(std::ptr::null(), |item| {
                inputs.keep(sys::TeamReferList {
                    data: inputs.list(item.iter().map(|item| item.to_raw(inputs)).collect()),
                    len: item.len(),
                })
            }),
            search_account_id: u8::from(self.search_account_id),
            search_team_nick: u8::from(self.search_team_nick),
            limit: self
                .limit
                .as_ref()
                .map_or(std::ptr::null(), std::ptr::from_ref),
            next_token: optional_view(self.next_token.as_deref()),
        }
    }
}
impl TeamClearJoinActionInfoOption {
    pub(crate) fn to_raw(&self, inputs: &Inputs) -> sys::TeamClearJoinActionInfoOption {
        sys::TeamClearJoinActionInfoOption {
            timestamp: self
                .timestamp
                .as_ref()
                .map_or(std::ptr::null(), std::ptr::from_ref),
            r#type: self
                .r#type
                .as_ref()
                .map_or(std::ptr::null(), |item| inputs.keep(i32::from(*item))),
        }
    }
}
