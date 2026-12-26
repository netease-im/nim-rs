use crate::*;

// SAFETY: The bridge borrows input views only during submission. request::send
// keeps user_data alive through completion, including synchronous failure.
// The success callbacks match the Team or () result of each request.
impl TeamService {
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
    /// 登录后同意入群邀请，可携带本次操作的附言和业务扩展。SDK 10.11.25 起支持。
    ///
    /// 成功时返回加入的群资料。客户端未初始化时返回 191001，其他错误见 [`Error`]。
    pub async fn accept_invitation_ex(
        &self,
        invitation_info: &TeamJoinActionInfo,
        params: &TeamJoinActionParams,
    ) -> Result<Team> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_accept_invitation_ex(
                &invitation_info.to_raw(inputs),
                &params.to_raw(),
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
    /// 登录后拒绝入群邀请，可携带本次操作的附言和业务扩展。SDK 10.11.25 起支持。
    ///
    /// 客户端未初始化时返回 191001，其他错误见 [`Error`]。
    pub async fn reject_invitation_ex(
        &self,
        invitation_info: &TeamJoinActionInfo,
        params: &TeamJoinActionParams,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_reject_invitation_ex(
                &invitation_info.to_raw(inputs),
                &params.to_raw(),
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
    /// 登录后申请加入群组，可携带本次操作的附言和业务扩展。SDK 10.11.25 起支持。
    ///
    /// 需要审批时，返回的 [`Team::team_id`] 为空。客户端未初始化时返回 191001，其他错误见 [`Error`]。
    ///
    /// ```no_run
    /// use nim::{Result, Team, TeamJoinActionParams, TeamService, TeamType};
    ///
    /// async fn join(service: &TeamService, team_id: &str) -> Result<Team> {
    ///     let params = TeamJoinActionParams {
    ///         postscript: Some("申请入群".into()),
    ///         server_extension: Some("source=qr".into()),
    ///     };
    ///     service.apply_join_team_ex(team_id, TeamType::Normal, &params).await
    /// }
    /// ```
    pub async fn apply_join_team_ex(
        &self,
        team_id: &str,
        team_type: TeamType,
        params: &TeamJoinActionParams,
    ) -> Result<Team> {
        request::send(|failure, user_data| unsafe {
            sys::nim_team_service_apply_join_team_ex(
                team_id.into(),
                i32::from(team_type),
                &params.to_raw(),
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
    /// 登录后同意入群申请，可携带本次操作的附言和业务扩展。SDK 10.11.25 起支持。
    ///
    /// 客户端未初始化时返回 191001，其他错误见 [`Error`]。
    pub async fn accept_join_application_ex(
        &self,
        application_info: &TeamJoinActionInfo,
        params: &TeamJoinActionParams,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_accept_join_application_ex(
                &application_info.to_raw(inputs),
                &params.to_raw(),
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
    /// 登录后拒绝入群申请，可携带本次操作的附言和业务扩展。SDK 10.11.25 起支持。
    ///
    /// 客户端未初始化时返回 191001，其他错误见 [`Error`]。
    pub async fn reject_join_application_ex(
        &self,
        application_info: &TeamJoinActionInfo,
        params: &TeamJoinActionParams,
    ) -> Result<()> {
        request::send(|failure, user_data| unsafe {
            let inputs = &Inputs::default();
            sys::nim_team_service_reject_join_application_ex(
                &application_info.to_raw(inputs),
                &params.to_raw(),
                Some(request::done),
                failure,
                user_data,
            )
        })
        .await
    }
}
