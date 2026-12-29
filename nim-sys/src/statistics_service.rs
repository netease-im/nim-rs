use std::ffi::c_void;
bridge_api! {
    pub fn nim_statistics_service_add_statistics_listener(
        listener: *const crate::StatisticsListener,
        handle: *mut *mut crate::StatisticsListenerHandle,
    ) -> crate::Error;
    pub fn nim_statistics_service_remove_statistics_listener(
        handle: *const crate::StatisticsListenerHandle,
    ) -> crate::Error;
    pub fn nim_statistics_service_release_statistics_listener(
        handle: *mut crate::StatisticsListenerHandle,
    );
    pub fn nim_statistics_service_get_database_infos(
        success: Option<unsafe extern "C" fn(*const crate::DatabaseInfoList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
}
