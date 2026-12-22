use crate::*;
/// 服务事件。数据由事件持有，可在接收后跨线程使用。
///
/// ```
/// use nim::StatisticsEvent;
/// fn matches_event(event: &StatisticsEvent) -> bool {
///     matches!(event, StatisticsEvent::DatabaseException(..))
/// }
/// ```
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum StatisticsEvent {
    /// 数据库相关异常
    DatabaseException(Error),
    /// 请求 LBS 的记录 SDK 10.9.60
    LBSRequestTransaction(LbsTransaction),
    /// 建立长连接结果记录 SDK 10.9.60
    ConnectRecord(ConnectionInfo),
}

#[derive(Default)]
pub(crate) struct StatisticsListener {
    pub(crate) on_database_exception: Option<RefHandler<Error>>,
    pub(crate) on_lbs_request_transaction: Option<RefHandler<LbsTransaction>>,
    pub(crate) on_connect_record: Option<RefHandler<ConnectionInfo>>,
}

impl StatisticsListener {
    pub(crate) fn events(tx: crate::event_stream::EventSender<StatisticsEvent>) -> Self {
        Self {
            on_database_exception: forward!(tx, |value| StatisticsEvent::DatabaseException(
                value.clone()
            )),
            on_lbs_request_transaction: forward!(tx, |value| {
                StatisticsEvent::LBSRequestTransaction(value.clone())
            }),
            on_connect_record: forward!(tx, |value| StatisticsEvent::ConnectRecord(value.clone())),
        }
    }
}
