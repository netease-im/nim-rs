use crate::*;
type SignallingOnOfflineEventHandler = Box<dyn Fn(&[SignallingEvent]) + Send + Sync>;
type SignallingOnSyncRoomInfoListHandler = Box<dyn Fn(&[SignallingRoomInfo]) + Send + Sync>;
/// 服务事件。数据由事件持有，可在接收后跨线程使用。
///
/// ```
/// use nim::SignallingServiceEvent;
/// fn matches_event(event: &SignallingServiceEvent) -> bool {
///     matches!(event, SignallingServiceEvent::OnlineEvent(..))
/// }
/// ```
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum SignallingServiceEvent {
    /// 在线事件
    OnlineEvent(SignallingEvent),
    /// 离线事件
    OfflineEvent(Vec<SignallingEvent>),
    /// 多端事件操作同步
    MultiClientEvent(SignallingEvent),
    /// 登录后，同步还在的信令频道房间列表
    SyncRoomInfoList(Vec<SignallingRoomInfo>),
}

#[derive(Default)]
pub(crate) struct SignallingListener {
    pub(crate) on_online_event: Option<RefHandler<SignallingEvent>>,
    pub(crate) on_offline_event: Option<SignallingOnOfflineEventHandler>,
    pub(crate) on_multi_client_event: Option<RefHandler<SignallingEvent>>,
    pub(crate) on_sync_room_info_list: Option<SignallingOnSyncRoomInfoListHandler>,
}

impl SignallingListener {
    pub(crate) fn events(tx: crate::event_stream::EventSender<SignallingServiceEvent>) -> Self {
        Self {
            on_online_event: forward!(tx, |value| SignallingServiceEvent::OnlineEvent(
                value.clone()
            )),
            on_offline_event: forward!(tx, |value| SignallingServiceEvent::OfflineEvent(
                value.to_vec()
            )),
            on_multi_client_event: forward!(tx, |value| SignallingServiceEvent::MultiClientEvent(
                value.clone()
            )),
            on_sync_room_info_list: forward!(tx, |value| SignallingServiceEvent::SyncRoomInfoList(
                value.to_vec()
            )),
        }
    }
}
