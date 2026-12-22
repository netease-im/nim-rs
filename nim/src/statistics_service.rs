use crate::*;
use listener::{dispatch, Subscribers};
pub(crate) static LISTENERS: Subscribers<StatisticsListener> = Subscribers::new();

pub(crate) fn statistics_listener(user_data: *mut c_void) -> sys::StatisticsListener {
    sys::StatisticsListener {
        has_listener: Some(has_listener),
        on_database_exception: Some(on_database_exception),
        on_lbs_request_transaction: Some(on_lbs_request_transaction),
        on_connect_record: Some(on_connect_record),
        release: Some(listener::release_registration_id),
        user_data,
    }
}

unsafe extern "C" fn has_listener(event: i32, user_data: *mut c_void) -> u8 {
    let registration_id = *user_data.cast::<u64>();
    use sys::statistics_event::*;
    listener::interested(&LISTENERS, registration_id, |l| match event {
        DATABASE_EXCEPTION => l.on_database_exception.is_some(),
        LBS_REQUEST_TRANSACTION => l.on_lbs_request_transaction.is_some(),
        CONNECT_RECORD => l.on_connect_record.is_some(),
        _ => false,
    }) as u8
}

unsafe extern "C" fn on_database_exception(error: sys::Error, user_data: *mut c_void) {
    let registration_id = *user_data.cast::<u64>();
    let error: Error = error_from(&error);
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_database_exception {
            f(&error);
        }
    });
}
unsafe extern "C" fn on_lbs_request_transaction(
    transaction: sys::LbsTransaction,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let transaction: LbsTransaction = LbsTransaction::from_raw(&transaction);
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_lbs_request_transaction {
            f(&transaction);
        }
    });
}
unsafe extern "C" fn on_connect_record(
    connection_info: sys::ConnectionInfo,
    user_data: *mut c_void,
) {
    let registration_id = *user_data.cast::<u64>();
    let connection_info: ConnectionInfo = ConnectionInfo::from_raw(&connection_info);
    dispatch(&LISTENERS, registration_id, |l| {
        if let Some(f) = &l.on_connect_record {
            f(&connection_info);
        }
    });
}
unsafe extern "C" fn receive_database_info_list(
    value: *const sys::DatabaseInfoList,
    user_data: *mut c_void,
) {
    request::result(user_data, value.as_ref(), |value| -> Vec<DatabaseInfo> {
        slice(value.data, value.len)
            .iter()
            .map(|v| DatabaseInfo::from_raw(v))
            .collect()
    });
}
impl StatisticsService {
    /// 订阅 [`StatisticsEvent`]。每次调用返回独立的有界事件流，丢弃流即退订。
    /// 客户端未初始化、实例失效或原生注册失败时返回错误。慢消费者处理见 [`EventStream`]。
    ///
    /// ```no_run
    /// use futures_util::StreamExt;
    /// use nim::{StatisticsService, StatisticsEvent, Result};
    ///
    /// async fn watch(service: &StatisticsService, mut handle: impl FnMut(StatisticsEvent)) -> Result<()> {
    ///     let mut events = service.subscribe()?;
    ///     while let Some(event) = events.next().await {
    ///         handle(event?);
    ///     }
    ///     Ok(())
    /// }
    /// ```
    pub fn subscribe(&self) -> Result<EventStream<StatisticsEvent>> {
        let (tx, stream) = event_stream::channel();
        let subscription = self.subscribe_listener(StatisticsListener::events(tx))?;
        Ok(stream.attach(subscription))
    }

    pub(crate) fn subscribe_listener(&self, listener: StatisticsListener) -> Result<Subscription> {
        unsafe {
            listener::subscribe_native(
                &LISTENERS,
                listener,
                statistics_listener,
                sys::nim_statistics_service_add_statistics_listener,
                sys::nim_statistics_service_remove_statistics_listener,
                sys::nim_statistics_service_release_statistics_listener,
            )
        }
    }
    /// 获取数据库信息。SDK 10.9.40 起支持。
    ///
    /// 成功时返回 `Vec<DatabaseInfo>`。客户端未初始化返回 191001，其他错误见 `Error`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use nim::*;
    ///
    /// async fn get_database_infos(service: &StatisticsService) -> Result<Vec<DatabaseInfo>> {
    ///     service.get_database_infos().await
    /// }
    /// ```
    pub async fn get_database_infos(&self) -> Result<Vec<DatabaseInfo>> {
        request::send(|failure, user_data| unsafe {
            sys::nim_statistics_service_get_database_infos(
                Some(receive_database_info_list),
                failure,
                user_data,
            )
        })
        .await
    }
}
