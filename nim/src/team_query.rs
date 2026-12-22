use crate::*;
impl TeamService {
    /// 获取当前已经加入的群组列表
    /// - `team_types` 要查询的群组类型列表。
    ///
    /// 成功时返回 `Vec<Team>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_joined_team_list(service: &TeamService, team_types: &[TeamType]) -> Result<Vec<Team>> {
    ///     service.get_joined_team_list(team_types).await
    /// }
    /// ```
    pub async fn get_joined_team_list(&self, team_types: &[TeamType]) -> Result<Vec<Team>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_get_joined_team_list(
                sys::TeamTypeList {
                    data: inputs.list(team_types.iter().map(|item| i32::from(*item)).collect()),
                    len: team_types.len(),
                },
                Some(crate::team_dispatch::receive_team_list),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 获取当前已经加入的群组数量
    /// - `team_types` 群组类型列表, 为空表示查询所有群类型
    ///
    /// 成功时返回已加入的群数量。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// fn get_joined_team_count(service: &TeamService, team_types: &[TeamType]) -> Result<u32> {
    ///     service.get_joined_team_count(team_types)
    /// }
    /// ```
    pub fn get_joined_team_count(&self, team_types: &[TeamType]) -> Result<u32> {
        with_service(|| {
            let mut result = 0;
            let inputs = &Inputs::default();
            check(unsafe {
                sys::nim_team_service_get_joined_team_count(
                    sys::TeamTypeList {
                        data: inputs.list(team_types.iter().map(|item| i32::from(*item)).collect()),
                        len: team_types.len(),
                    },
                    &mut result,
                )
            })?;
            Ok(result)
        })
    }
    /// 获取当前自己为群主的群组列表。SDK 10.9.60 起支持。
    /// - `team_types` 要查询的群组类型列表。
    ///
    /// 成功时返回 `Vec<Team>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_owner_team_list(service: &TeamService, team_types: &[TeamType]) -> Result<Vec<Team>> {
    ///     service.get_owner_team_list(team_types).await
    /// }
    /// ```
    pub async fn get_owner_team_list(&self, team_types: &[TeamType]) -> Result<Vec<Team>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_get_owner_team_list(
                sys::TeamTypeList {
                    data: inputs.list(team_types.iter().map(|item| i32::from(*item)).collect()),
                    len: team_types.len(),
                },
                Some(crate::team_dispatch::receive_team_list),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 获取当前自己为管理员的群组列表（包括自己是群主的群）。SDK 10.9.60 起支持。
    /// - `team_types` 要查询的群组类型列表。
    ///
    /// 成功时返回 `Vec<Team>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_manager_team_list(service: &TeamService, team_types: &[TeamType]) -> Result<Vec<Team>> {
    ///     service.get_manager_team_list(team_types).await
    /// }
    /// ```
    pub async fn get_manager_team_list(&self, team_types: &[TeamType]) -> Result<Vec<Team>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_get_manager_team_list(
                sys::TeamTypeList {
                    data: inputs.list(team_types.iter().map(|item| i32::from(*item)).collect()),
                    len: team_types.len(),
                },
                Some(crate::team_dispatch::receive_team_list),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 获取群组成员列表
    /// - `team_id` 群组 id
    /// - `team_type` 群组类型
    /// - `query_option` 群组成员查询选项
    ///
    /// 成功时返回 `TeamMemberListResult`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_team_member_list(service: &TeamService, team_id: &str, team_type: TeamType, query_option: &TeamMemberQueryOption) -> Result<TeamMemberListResult> {
    ///     service.get_team_member_list(team_id, team_type, query_option).await
    /// }
    /// ```
    pub async fn get_team_member_list(
        &self,
        team_id: &str,
        team_type: TeamType,
        query_option: &TeamMemberQueryOption,
    ) -> Result<TeamMemberListResult> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_get_team_member_list(
                team_id.into(),
                i32::from(team_type),
                &query_option.to_raw(inputs),
                Some(crate::team_dispatch::receive_team_member_list_result),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 根据账号 ID 列表获取群组成员列表
    /// - `team_id` 群组 id
    /// - `team_type` 群组类型
    /// - `account_ids` 账号 ID 列表
    ///
    /// 成功时返回 `Vec<TeamMember>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_team_member_list_by_ids(service: &TeamService, team_id: &str, team_type: TeamType, account_ids: &[String]) -> Result<Vec<TeamMember>> {
    ///     service.get_team_member_list_by_ids(team_id, team_type, account_ids).await
    /// }
    /// ```
    pub async fn get_team_member_list_by_ids(
        &self,
        team_id: &str,
        team_type: TeamType,
        account_ids: &[String],
    ) -> Result<Vec<TeamMember>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_get_team_member_list_by_ids(
                team_id.into(),
                i32::from(team_type),
                sys::StringList {
                    data: inputs.list(
                        account_ids
                            .iter()
                            .map(|item| item.as_str().into())
                            .collect(),
                    ),
                    len: account_ids.len(),
                },
                Some(crate::team_dispatch::receive_team_member_list),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 根据账号 ID 列表获取群组成员邀请人
    /// - `team_id` 群组 id
    /// - `team_type` 群组类型
    /// - `account_ids` 账号 ID 列表
    ///
    /// 成功时返回 `BTreeMap<String, String>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_team_member_invitor(service: &TeamService, team_id: &str, team_type: TeamType, account_ids: &[String]) -> Result<std::collections::BTreeMap<String, String>> {
    ///     service.get_team_member_invitor(team_id, team_type, account_ids).await
    /// }
    /// ```
    pub async fn get_team_member_invitor(
        &self,
        team_id: &str,
        team_type: TeamType,
        account_ids: &[String],
    ) -> Result<BTreeMap<String, String>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_get_team_member_invitor(
                team_id.into(),
                i32::from(team_type),
                sys::StringList {
                    data: inputs.list(
                        account_ids
                            .iter()
                            .map(|item| item.as_str().into())
                            .collect(),
                    ),
                    len: account_ids.len(),
                },
                Some(crate::team_dispatch::receive_string_map),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 获取群加入相关信息
    /// - `option` 查询参数
    ///
    /// 成功时返回 `TeamJoinActionInfoResult`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_team_join_action_info_list(service: &TeamService, option: &TeamJoinActionInfoQueryOption) -> Result<TeamJoinActionInfoResult> {
    ///     service.get_team_join_action_info_list(option).await
    /// }
    /// ```
    pub async fn get_team_join_action_info_list(
        &self,
        option: &TeamJoinActionInfoQueryOption,
    ) -> Result<TeamJoinActionInfoResult> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_get_team_join_action_info_list(
                &option.to_raw(inputs),
                Some(crate::team_dispatch::receive_team_join_action_info_result),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 根据关键字搜索群组，混合搜索高级群和超大群，使用 LIKE 方式匹配，只搜索群名称
    /// - `keyword` 关键字
    ///
    /// 成功时返回 `Vec<Team>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn search_team_by_keyword(service: &TeamService, keyword: &str) -> Result<Vec<Team>> {
    ///     service.search_team_by_keyword(keyword).await
    /// }
    /// ```
    pub async fn search_team_by_keyword(&self, keyword: &str) -> Result<Vec<Team>> {
        request::send(|failure, user_data| unsafe {
            sys::nim_team_service_search_team_by_keyword(
                keyword.into(),
                Some(crate::team_dispatch::receive_team_list),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 本地全文检索群组，混合搜索高级群和超大群，使用 FTS 方式匹配
    /// - `params` 群信息检索参数
    ///
    /// 成功时返回 `Vec<Team>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn search_teams(service: &TeamService, params: &TeamSearchParams) -> Result<Vec<Team>> {
    ///     service.search_teams(params).await
    /// }
    /// ```
    pub async fn search_teams(&self, params: &TeamSearchParams) -> Result<Vec<Team>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_search_teams(
                &params.to_raw(inputs),
                Some(crate::team_dispatch::receive_team_list),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 根据关键字搜索群组成员
    /// - `option` 搜索选项 TeamMemberSearchOption
    ///
    /// 成功时返回 `TeamMemberListResult`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn search_team_members(service: &TeamService, option: &TeamMemberSearchOption) -> Result<TeamMemberListResult> {
    ///     service.search_team_members(option).await
    /// }
    /// ```
    pub async fn search_team_members(
        &self,
        option: &TeamMemberSearchOption,
    ) -> Result<TeamMemberListResult> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_search_team_members(
                &option.to_raw(inputs),
                Some(crate::team_dispatch::receive_team_member_list_result),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 本地全文检索群组成员，混合搜索高级群和超大群，使用 FTS 方式匹配，搜索用户账号和群昵称
    /// - `params` 群成员检索参数
    ///
    /// 成功时返回 `BTreeMap<TeamRefer, Vec<TeamMember>>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn search_team_members_ex(service: &TeamService, params: &SearchTeamMemberParams) -> Result<std::collections::BTreeMap<TeamRefer, Vec<TeamMember>>> {
    ///     service.search_team_members_ex(params).await
    /// }
    /// ```
    pub async fn search_team_members_ex(
        &self,
        params: &SearchTeamMemberParams,
    ) -> Result<BTreeMap<TeamRefer, Vec<TeamMember>>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_search_team_members_ex(
                &params.to_raw(inputs),
                Some(crate::team_dispatch::receive_team_refer_team_member_list_map),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 添加特别关注群成员列表
    /// - `team_id` 群组 ID
    /// - `team_type` 群组类型
    /// - `account_ids` 账号 ID 列表
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn add_team_members_follow(service: &TeamService, team_id: &str, team_type: TeamType, account_ids: &[String]) -> Result<()> {
    ///     service.add_team_members_follow(team_id, team_type, account_ids).await
    /// }
    /// ```
    pub async fn add_team_members_follow(
        &self,
        team_id: &str,
        team_type: TeamType,
        account_ids: &[String],
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_add_team_members_follow(
                team_id.into(),
                i32::from(team_type),
                sys::StringList {
                    data: inputs.list(
                        account_ids
                            .iter()
                            .map(|item| item.as_str().into())
                            .collect(),
                    ),
                    len: account_ids.len(),
                },
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 移除特别关注群成员列表
    /// - `team_id` 群组 ID
    /// - `team_type` 群组类型
    /// - `account_ids` 账号 ID 列表
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn remove_team_members_follow(service: &TeamService, team_id: &str, team_type: TeamType, account_ids: &[String]) -> Result<()> {
    ///     service.remove_team_members_follow(team_id, team_type, account_ids).await
    /// }
    /// ```
    pub async fn remove_team_members_follow(
        &self,
        team_id: &str,
        team_type: TeamType,
        account_ids: &[String],
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_remove_team_members_follow(
                team_id.into(),
                i32::from(team_type),
                sys::StringList {
                    data: inputs.list(
                        account_ids
                            .iter()
                            .map(|item| item.as_str().into())
                            .collect(),
                    ),
                    len: account_ids.len(),
                },
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 清空所有群申请
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn clear_all_team_join_action_info(service: &TeamService) -> Result<()> {
    ///     service.clear_all_team_join_action_info().await
    /// }
    /// ```
    pub async fn clear_all_team_join_action_info(&self) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            sys::nim_team_service_clear_all_team_join_action_info(
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 按条件清空群申请
    /// - `option` 清空条件 TeamClearJoinActionInfoOption
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn clear_all_team_join_action_info_ex(service: &TeamService, option: &TeamClearJoinActionInfoOption) -> Result<()> {
    ///     service.clear_all_team_join_action_info_ex(option).await
    /// }
    /// ```
    pub async fn clear_all_team_join_action_info_ex(
        &self,
        option: &TeamClearJoinActionInfoOption,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_clear_all_team_join_action_info_ex(
                &option.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 删除群申请
    /// - `application_info` 群申请信息
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn delete_team_join_action_info(service: &TeamService, application_info: &TeamJoinActionInfo) -> Result<()> {
    ///     service.delete_team_join_action_info(application_info).await
    /// }
    /// ```
    pub async fn delete_team_join_action_info(
        &self,
        application_info: &TeamJoinActionInfo,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_delete_team_join_action_info(
                &application_info.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 获取自己所有加入的群的自己群成员信息。SDK 10.9.0 起支持。
    /// - `team_types` 如果列表为空，表示查询所有所有群类型
    ///
    /// 成功时返回 `Vec<TeamMember>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_joined_team_members(service: &TeamService, team_types: &[TeamType]) -> Result<Vec<TeamMember>> {
    ///     service.get_joined_team_members(team_types).await
    /// }
    /// ```
    pub async fn get_joined_team_members(
        &self,
        team_types: &[TeamType],
    ) -> Result<Vec<TeamMember>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_get_joined_team_members(
                sys::TeamTypeList {
                    data: inputs.list(team_types.iter().map(|item| i32::from(*item)).collect()),
                    len: team_types.len(),
                },
                Some(crate::team_dispatch::receive_team_member_list),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 获取群申请/邀请未读数量。SDK 10.9.20 起支持。
    ///
    /// 成功时返回 `u32`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_team_join_action_info_unread_count(service: &TeamService) -> Result<u32> {
    ///     service.get_team_join_action_info_unread_count().await
    /// }
    /// ```
    pub async fn get_team_join_action_info_unread_count(&self) -> Result<u32> {
        request::send(|failure, user_data| unsafe {
            sys::nim_team_service_get_team_join_action_info_unread_count(
                Some(request::count),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 设置群申请/邀请已读。SDK 10.9.20 起支持。
    /// - `application_info` 群申请信息，不设置则标记所有群申请信息为已读
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn set_team_join_action_info_read(service: &TeamService, application_info: Option<&TeamJoinActionInfo>) -> Result<()> {
    ///     service.set_team_join_action_info_read(application_info).await
    /// }
    /// ```
    pub async fn set_team_join_action_info_read(
        &self,
        application_info: Option<&TeamJoinActionInfo>,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_set_team_join_action_info_read(
                application_info.map_or(std::ptr::null(), |item| inputs.keep(item.to_raw(inputs))),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
}
