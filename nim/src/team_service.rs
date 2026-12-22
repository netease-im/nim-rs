use crate::*;
use listener::Subscribers;
pub(crate) static LISTENERS: Subscribers<TeamListener> = Subscribers::new();
impl TeamService {
    /// 订阅 [`TeamEvent`]。每次调用返回独立的有界事件流，丢弃流即退订。
    /// 客户端未初始化、实例失效或原生注册失败时返回错误。慢消费者处理见 [`EventStream`]。
    ///
    /// ```no_run
    /// use futures_util::StreamExt;
    /// use nim::{TeamService, TeamEvent, Result};
    ///
    /// async fn watch(service: &TeamService, mut handle: impl FnMut(TeamEvent)) -> Result<()> {
    ///     let mut events = service.subscribe()?;
    ///     while let Some(event) = events.next().await {
    ///         handle(event?);
    ///     }
    ///     Ok(())
    /// }
    /// ```
    pub fn subscribe(&self) -> Result<EventStream<TeamEvent>> {
        let (tx, stream) = event_stream::channel();
        let subscription = self.subscribe_listener(TeamListener::events(tx))?;
        Ok(stream.attach(subscription))
    }

    pub(crate) fn subscribe_listener(&self, listener: TeamListener) -> Result<Subscription> {
        unsafe {
            listener::subscribe_native(
                &LISTENERS,
                listener,
                team_dispatch::team_listener,
                sys::nim_team_service_add_team_listener,
                sys::nim_team_service_remove_team_listener,
                sys::nim_team_service_release_team_listener,
            )
        }
    }
    /// 创建群组
    /// - `create_team_params` 创建群组参数
    /// - `invitee_account_ids` 群组创建时, 同时被邀请加入群的成员列表
    /// - `postscript` 群组创建时, 邀请入群的附言
    /// - `antispam_config` 反垃圾配置
    ///
    /// 成功时返回 `CreateTeamResult`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn create_team(service: &TeamService, create_team_params: &CreateTeamParams, invitee_account_ids: &[String], postscript: &str, antispam_config: &AntispamConfig) -> Result<CreateTeamResult> {
    ///     service.create_team(create_team_params, invitee_account_ids, postscript, antispam_config).await
    /// }
    /// ```
    pub async fn create_team(
        &self,
        create_team_params: &CreateTeamParams,
        invitee_account_ids: &[String],
        postscript: &str,
        antispam_config: &AntispamConfig,
    ) -> Result<CreateTeamResult> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_create_team(
                &create_team_params.to_raw(inputs),
                sys::StringList {
                    data: inputs.list(
                        invitee_account_ids
                            .iter()
                            .map(|item| item.as_str().into())
                            .collect(),
                    ),
                    len: invitee_account_ids.len(),
                },
                postscript.into(),
                &antispam_config.to_raw(inputs),
                Some(crate::team_dispatch::receive_create_team_result),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 修改群组信息
    /// - `team_id` 群组 id
    /// - `team_type` 群组类型
    /// - `update_team_info_params` 修改群组信息参数
    /// - `antispam_config` 反垃圾配置
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn update_team_info(service: &TeamService, team_id: &str, team_type: TeamType, update_team_info_params: &UpdateTeamInfoParams, antispam_config: &AntispamConfig) -> Result<()> {
    ///     service.update_team_info(team_id, team_type, update_team_info_params, antispam_config).await
    /// }
    /// ```
    pub async fn update_team_info(
        &self,
        team_id: &str,
        team_type: TeamType,
        update_team_info_params: &UpdateTeamInfoParams,
        antispam_config: &AntispamConfig,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_update_team_info(
                team_id.into(),
                i32::from(team_type),
                &update_team_info_params.to_raw(inputs),
                &antispam_config.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 退出群组
    /// - `team_id` 群组 id
    /// - `team_type` 群组类型
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn leave_team(service: &TeamService, team_id: &str, team_type: TeamType) -> Result<()> {
    ///     service.leave_team(team_id, team_type).await
    /// }
    /// ```
    pub async fn leave_team(&self, team_id: &str, team_type: TeamType) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            sys::nim_team_service_leave_team(
                team_id.into(),
                i32::from(team_type),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 获取群组信息
    /// - `team_id` 群组 id
    /// - `team_type` 群组类型
    ///
    /// 成功时返回 `Team`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_team_info(service: &TeamService, team_id: &str, team_type: TeamType) -> Result<Team> {
    ///     service.get_team_info(team_id, team_type).await
    /// }
    /// ```
    pub async fn get_team_info(&self, team_id: &str, team_type: TeamType) -> Result<Team> {
        request::send(|failure, user_data| unsafe {
            sys::nim_team_service_get_team_info(
                team_id.into(),
                i32::from(team_type),
                Some(crate::team_dispatch::receive_team),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 根据群组 ID 获取群组信息
    /// - `team_ids` 群组 id 列表
    /// - `team_type` 群组类型
    ///
    /// 成功时返回 `Vec<Team>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_team_info_by_ids(service: &TeamService, team_ids: &[String], team_type: TeamType) -> Result<Vec<Team>> {
    ///     service.get_team_info_by_ids(team_ids, team_type).await
    /// }
    /// ```
    pub async fn get_team_info_by_ids(
        &self,
        team_ids: &[String],
        team_type: TeamType,
    ) -> Result<Vec<Team>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_get_team_info_by_ids(
                sys::StringList {
                    data: inputs.list(team_ids.iter().map(|item| item.as_str().into()).collect()),
                    len: team_ids.len(),
                },
                i32::from(team_type),
                Some(crate::team_dispatch::receive_team_list),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 从云端获取群组信息。SDK 10.9.60 起支持。
    /// - `team_id` 群组 id
    /// - `team_type` 群组类型
    ///
    /// 成功时返回 `Team`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_team_info_from_cloud(service: &TeamService, team_id: &str, team_type: TeamType) -> Result<Team> {
    ///     service.get_team_info_from_cloud(team_id, team_type).await
    /// }
    /// ```
    pub async fn get_team_info_from_cloud(
        &self,
        team_id: &str,
        team_type: TeamType,
    ) -> Result<Team> {
        request::send(|failure, user_data| unsafe {
            sys::nim_team_service_get_team_info_from_cloud(
                team_id.into(),
                i32::from(team_type),
                Some(crate::team_dispatch::receive_team),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 解散群组
    /// - `team_id` 群组 id
    /// - `team_type` 群组类型
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn dismiss_team(service: &TeamService, team_id: &str, team_type: TeamType) -> Result<()> {
    ///     service.dismiss_team(team_id, team_type).await
    /// }
    /// ```
    pub async fn dismiss_team(&self, team_id: &str, team_type: TeamType) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            sys::nim_team_service_dismiss_team(
                team_id.into(),
                i32::from(team_type),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 邀请成员加入群组
    /// - `team_id` 群组 id
    /// - `team_type` 群组类型
    /// - `invitee_account_ids` 被邀请人 id 列表
    /// - `postscript` 邀请附言
    ///
    /// 成功时返回 `Vec<String>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn invite_member(service: &TeamService, team_id: &str, team_type: TeamType, invitee_account_ids: &[String], postscript: &str) -> Result<Vec<String>> {
    ///     service.invite_member(team_id, team_type, invitee_account_ids, postscript).await
    /// }
    /// ```
    pub async fn invite_member(
        &self,
        team_id: &str,
        team_type: TeamType,
        invitee_account_ids: &[String],
        postscript: &str,
    ) -> Result<Vec<String>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_invite_member(
                team_id.into(),
                i32::from(team_type),
                sys::StringList {
                    data: inputs.list(
                        invitee_account_ids
                            .iter()
                            .map(|item| item.as_str().into())
                            .collect(),
                    ),
                    len: invitee_account_ids.len(),
                },
                postscript.into(),
                Some(request::strings),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 邀请成员加入群组
    /// - `team_id` 群组 id
    /// - `team_type` 群组类型
    /// - `invitee_params` 被邀请加入群的参数
    ///
    /// 成功时返回 `Vec<String>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn invite_member_ex(service: &TeamService, team_id: &str, team_type: TeamType, invitee_params: &TeamInviteParams) -> Result<Vec<String>> {
    ///     service.invite_member_ex(team_id, team_type, invitee_params).await
    /// }
    /// ```
    pub async fn invite_member_ex(
        &self,
        team_id: &str,
        team_type: TeamType,
        invitee_params: &TeamInviteParams,
    ) -> Result<Vec<String>> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_invite_member_ex(
                team_id.into(),
                i32::from(team_type),
                &invitee_params.to_raw(inputs),
                Some(request::strings),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 同意邀请入群
    /// - `invitation_info` 要接受的入群邀请记录。
    ///
    /// 成功时返回 `Team`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn accept_invitation(service: &TeamService, invitation_info: &TeamJoinActionInfo) -> Result<Team> {
    ///     service.accept_invitation(invitation_info).await
    /// }
    /// ```
    pub async fn accept_invitation(&self, invitation_info: &TeamJoinActionInfo) -> Result<Team> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_accept_invitation(
                &invitation_info.to_raw(inputs),
                Some(crate::team_dispatch::receive_team),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 拒绝邀请入群
    /// - `invitation_info` 要拒绝的入群邀请记录。
    /// - `postscript` 拒绝邀请的理由附言
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn reject_invitation(service: &TeamService, invitation_info: &TeamJoinActionInfo, postscript: &str) -> Result<()> {
    ///     service.reject_invitation(invitation_info, postscript).await
    /// }
    /// ```
    pub async fn reject_invitation(
        &self,
        invitation_info: &TeamJoinActionInfo,
        postscript: &str,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_reject_invitation(
                &invitation_info.to_raw(inputs),
                postscript.into(),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 踢出群组成员
    /// - `team_id` 群组 id
    /// - `team_type` 群组类型
    /// - `member_account_ids` 踢出群组的成员账号列表
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn kick_member(service: &TeamService, team_id: &str, team_type: TeamType, member_account_ids: &[String]) -> Result<()> {
    ///     service.kick_member(team_id, team_type, member_account_ids).await
    /// }
    /// ```
    pub async fn kick_member(
        &self,
        team_id: &str,
        team_type: TeamType,
        member_account_ids: &[String],
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_kick_member(
                team_id.into(),
                i32::from(team_type),
                sys::StringList {
                    data: inputs.list(
                        member_account_ids
                            .iter()
                            .map(|item| item.as_str().into())
                            .collect(),
                    ),
                    len: member_account_ids.len(),
                },
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 申请加入群组
    /// - `team_id` 群组 id
    /// - `team_type` 群组类型
    /// - `postscript` 申请入群的附言
    ///
    /// 成功时返回 `Team`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn apply_join_team(service: &TeamService, team_id: &str, team_type: TeamType, postscript: &str) -> Result<Team> {
    ///     service.apply_join_team(team_id, team_type, postscript).await
    /// }
    /// ```
    pub async fn apply_join_team(
        &self,
        team_id: &str,
        team_type: TeamType,
        postscript: &str,
    ) -> Result<Team> {
        request::send(|failure, user_data| unsafe {
            sys::nim_team_service_apply_join_team(
                team_id.into(),
                i32::from(team_type),
                postscript.into(),
                Some(crate::team_dispatch::receive_team),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 接受入群申请
    /// - `application_info` 要批准的入群申请记录。
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn accept_join_application(service: &TeamService, application_info: &TeamJoinActionInfo) -> Result<()> {
    ///     service.accept_join_application(application_info).await
    /// }
    /// ```
    pub async fn accept_join_application(
        &self,
        application_info: &TeamJoinActionInfo,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_accept_join_application(
                &application_info.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 拒绝入群申请
    /// - `application_info` 要拒绝的入群申请记录。
    /// - `postscript` 拒绝入群申请的附言
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn reject_join_application(service: &TeamService, application_info: &TeamJoinActionInfo, postscript: &str) -> Result<()> {
    ///     service.reject_join_application(application_info, postscript).await
    /// }
    /// ```
    pub async fn reject_join_application(
        &self,
        application_info: &TeamJoinActionInfo,
        postscript: &str,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_reject_join_application(
                &application_info.to_raw(inputs),
                postscript.into(),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 设置成员角色
    /// - `team_id` 群组 id
    /// - `team_type` 群组类型
    /// - `member_account_id` 成员 id
    /// - `member_role` 设置新的角色类型
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn update_team_member_role(service: &TeamService, team_id: &str, team_type: TeamType, member_account_id: &[String], member_role: TeamMemberRole) -> Result<()> {
    ///     service.update_team_member_role(team_id, team_type, member_account_id, member_role).await
    /// }
    /// ```
    pub async fn update_team_member_role(
        &self,
        team_id: &str,
        team_type: TeamType,
        member_account_id: &[String],
        member_role: TeamMemberRole,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_update_team_member_role(
                team_id.into(),
                i32::from(team_type),
                sys::StringList {
                    data: inputs.list(
                        member_account_id
                            .iter()
                            .map(|item| item.as_str().into())
                            .collect(),
                    ),
                    len: member_account_id.len(),
                },
                i32::from(member_role),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 移交群主
    /// - `team_id` 群组 id
    /// - `team_type` 群组类型
    /// - `account_id` 新群主 id
    /// - `leave` 是否同时退出群组
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn transfer_team_owner(service: &TeamService, team_id: &str, team_type: TeamType, account_id: &str, leave: bool) -> Result<()> {
    ///     service.transfer_team_owner(team_id, team_type, account_id, leave).await
    /// }
    /// ```
    pub async fn transfer_team_owner(
        &self,
        team_id: &str,
        team_type: TeamType,
        account_id: &str,
        leave: bool,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            sys::nim_team_service_transfer_team_owner(
                team_id.into(),
                i32::from(team_type),
                account_id.into(),
                u8::from(leave),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 修改自己的群成员信息
    /// - `team_id` 群组 id
    /// - `team_type` 群组类型
    /// - `member_info_params` 修改群成员信息参数
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn update_self_team_member_info(service: &TeamService, team_id: &str, team_type: TeamType, member_info_params: &UpdateSelfMemberInfoParams) -> Result<()> {
    ///     service.update_self_team_member_info(team_id, team_type, member_info_params).await
    /// }
    /// ```
    pub async fn update_self_team_member_info(
        &self,
        team_id: &str,
        team_type: TeamType,
        member_info_params: &UpdateSelfMemberInfoParams,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_update_self_team_member_info(
                team_id.into(),
                i32::from(team_type),
                &member_info_params.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 修改群成员昵称
    /// - `team_id` 群组 id
    /// - `team_type` 群组类型
    /// - `account_id` 群成员 id
    /// - `team_nick` 修改后的群昵称。
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn update_team_member_nick(service: &TeamService, team_id: &str, team_type: TeamType, account_id: &str, team_nick: &str) -> Result<()> {
    ///     service.update_team_member_nick(team_id, team_type, account_id, team_nick).await
    /// }
    /// ```
    pub async fn update_team_member_nick(
        &self,
        team_id: &str,
        team_type: TeamType,
        account_id: &str,
        team_nick: &str,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            sys::nim_team_service_update_team_member_nick(
                team_id.into(),
                i32::from(team_type),
                account_id.into(),
                team_nick.into(),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 修改群成员昵称
    /// - `team_id` 群组 id
    /// - `team_type` 群组类型
    /// - `nick_params` 修改群成员昵称参数
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn update_team_member_nick_ex(service: &TeamService, team_id: &str, team_type: TeamType, nick_params: &UpdateMemberNickParams) -> Result<()> {
    ///     service.update_team_member_nick_ex(team_id, team_type, nick_params).await
    /// }
    /// ```
    pub async fn update_team_member_nick_ex(
        &self,
        team_id: &str,
        team_type: TeamType,
        nick_params: &UpdateMemberNickParams,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_update_team_member_nick_ex(
                team_id.into(),
                i32::from(team_type),
                &nick_params.to_raw(inputs),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 设置群组禁言模式
    /// - `team_id` 群组 id
    /// - `team_type` 群组类型
    /// - `chat_banned_mode` 群组禁言模式
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn set_team_chat_banned_mode(service: &TeamService, team_id: &str, team_type: TeamType, chat_banned_mode: TeamChatBannedMode) -> Result<()> {
    ///     service.set_team_chat_banned_mode(team_id, team_type, chat_banned_mode).await
    /// }
    /// ```
    pub async fn set_team_chat_banned_mode(
        &self,
        team_id: &str,
        team_type: TeamType,
        chat_banned_mode: TeamChatBannedMode,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            sys::nim_team_service_set_team_chat_banned_mode(
                team_id.into(),
                i32::from(team_type),
                i32::from(chat_banned_mode),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
    /// 设置群组成员聊天禁言状态
    /// - `team_id` 群组 id
    /// - `team_type` 群组类型
    /// - `account_id` 群成员 id
    /// - `chat_banned` 是否禁言
    ///
    /// 成功时返回 `Ok(())`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn set_team_member_chat_banned_status(service: &TeamService, team_id: &str, team_type: TeamType, account_id: &str, chat_banned: bool) -> Result<()> {
    ///     service.set_team_member_chat_banned_status(team_id, team_type, account_id, chat_banned).await
    /// }
    /// ```
    pub async fn set_team_member_chat_banned_status(
        &self,
        team_id: &str,
        team_type: TeamType,
        account_id: &str,
        chat_banned: bool,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            sys::nim_team_service_set_team_member_chat_banned_status(
                team_id.into(),
                i32::from(team_type),
                account_id.into(),
                u8::from(chat_banned),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
}
