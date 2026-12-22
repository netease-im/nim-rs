use crate::*;
type UserOnUserProfileChangedHandler = Box<dyn Fn(&[User]) + Send + Sync>;
type UserOnBlockListRemovedHandler = Box<dyn Fn(&str) + Send + Sync>;
/// 服务事件。数据由事件持有，可在接收后跨线程使用。
///
/// ```
/// use nim::UserEvent;
/// fn matches_event(event: &UserEvent) -> bool {
///     matches!(event, UserEvent::UserProfileChanged(..))
/// }
/// ```
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum UserEvent {
    /// 用户资料变更
    UserProfileChanged(Vec<User>),
    /// 添加黑名单
    BlockListAdded(User),
    /// 移除黑名单
    BlockListRemoved(String),
}

#[derive(Default)]
pub(crate) struct UserListener {
    pub(crate) on_user_profile_changed: Option<UserOnUserProfileChangedHandler>,
    pub(crate) on_block_list_added: Option<RefHandler<User>>,
    pub(crate) on_block_list_removed: Option<UserOnBlockListRemovedHandler>,
}

impl UserListener {
    pub(crate) fn events(tx: crate::event_stream::EventSender<UserEvent>) -> Self {
        Self {
            on_user_profile_changed: forward!(tx, |value| UserEvent::UserProfileChanged(
                value.to_vec()
            )),
            on_block_list_added: forward!(tx, |value| UserEvent::BlockListAdded(value.clone())),
            on_block_list_removed: forward!(tx, |value| UserEvent::BlockListRemoved(
                value.to_owned()
            )),
        }
    }
}
