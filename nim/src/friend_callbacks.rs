use crate::*;
type FriendOnFriendDeletedHandler = Box<dyn Fn(&str, FriendDeletionType) + Send + Sync>;
/// 服务事件。数据由事件持有，可在接收后跨线程使用。
///
/// ```
/// use nim::FriendEvent;
/// fn matches_event(event: &FriendEvent) -> bool {
///     matches!(event, FriendEvent::FriendAdded(..))
/// }
/// ```
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum FriendEvent {
    /// 添加好友
    FriendAdded(Friend),
    /// 删除好友
    FriendDeleted(String, FriendDeletionType),
    /// 添加好友申请
    FriendAddApplication(FriendAddApplication),
    /// 添加好友申请被拒绝
    FriendAddRejected(FriendAddApplication),
    /// 更新好友信息
    FriendInfoChanged(Friend),
}

#[derive(Default)]
pub(crate) struct FriendListener {
    pub(crate) on_friend_added: Option<RefHandler<Friend>>,
    pub(crate) on_friend_deleted: Option<FriendOnFriendDeletedHandler>,
    pub(crate) on_friend_add_application: Option<RefHandler<FriendAddApplication>>,
    pub(crate) on_friend_add_rejected: Option<RefHandler<FriendAddApplication>>,
    pub(crate) on_friend_info_changed: Option<RefHandler<Friend>>,
}

impl FriendListener {
    pub(crate) fn events(tx: crate::event_stream::EventSender<FriendEvent>) -> Self {
        Self {
            on_friend_added: forward!(tx, |value| FriendEvent::FriendAdded(value.clone())),
            on_friend_deleted: forward!(tx, |value, detail| FriendEvent::FriendDeleted(
                value.to_owned(),
                detail
            )),
            on_friend_add_application: forward!(tx, |value| FriendEvent::FriendAddApplication(
                value.clone()
            )),
            on_friend_add_rejected: forward!(tx, |value| FriendEvent::FriendAddRejected(
                value.clone()
            )),
            on_friend_info_changed: forward!(tx, |value| FriendEvent::FriendInfoChanged(
                value.clone()
            )),
        }
    }
}
