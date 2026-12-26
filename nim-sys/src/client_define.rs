use crate::{RouteConfig, StringList, StringView};

#[repr(C)]
pub struct TransportLayerSecurityOption {
    pub ssl_connection: u8,
    pub allow_self_signed_cert: u8,
    pub skip_host_cert_check: u8,
    pub client_ca_file_path: StringView,
}

#[repr(C)]
pub struct LinkArrangementRule {
    pub r#type: i32,
    pub count: u32,
}

#[repr(C)]
pub struct LinkArrangementRuleList {
    pub data: *const LinkArrangementRule,
    pub len: usize,
}

impl From<&[LinkArrangementRule]> for LinkArrangementRuleList {
    fn from(items: &[LinkArrangementRule]) -> Self {
        Self {
            data: items.as_ptr(),
            len: items.len(),
        }
    }
}

#[repr(C)]
pub struct LinkOption {
    pub link_timeout: u64,
    pub protocol_timeout: u64,
    pub hand_shake_type: i32,
    pub asymmetric_encryption_algorithm: i32,
    /// TCP 加密算法。RC4 = 1，AES-128 = 2，SM4-ECB = 4，SM4-CBC = 128，SM4-GCM = 256。
    /// SM4 系列要求 `hand_shake_type` 为 0。
    pub symmetric_encryption_algorithm: i32,
    pub link_arrangement_rules: LinkArrangementRuleList,
    pub tls_option: TransportLayerSecurityOption,
}

#[repr(C)]
pub struct FcsOption {
    pub fcs_auth_type: i32,
    pub custom_auth_refer: StringView,
    pub custom_auth_ua: StringView,
    pub ssl_verify: u8,
}

#[repr(C)]
pub struct PrivateServerOption {
    pub ip_protocol_version: i32,
    pub lbs_addresses: StringList,
    pub nos_lbs_address: StringView,
    pub default_link_address: StringView,
    pub default_link_address_ipv6: StringView,
    pub default_nos_upload_address: StringView,
    pub default_nos_upload_host: StringView,
    pub nos_download_address: StringView,
    pub nos_accelerate_hosts: StringList,
    pub nos_accelerate_address: StringView,
    pub nos_accelerate_enabled: u8,
    pub nos_max_upload_part_size: u64,
    pub probe_ipv4_url: StringView,
    pub probe_ipv6_url: StringView,
    pub asymmetric_encryption_key_a: StringView,
    pub asymmetric_encryption_key_b: StringView,
    pub asymmetric_encryption_key_version: u32,
}

#[repr(C)]
pub struct DatabaseOption {
    pub encryption_key: StringView,
    pub enable_backup: u8,
    pub enable_restore: u8,
    pub backup_folder: StringView,
    pub sqlcipher_version: i32,
    pub backup_interval_time_in_seconds: u64,
}

#[repr(C)]
pub struct BasicOption {
    pub use_https: u8,
    pub use_httpdns: u8,
    pub enable_cloud_conversation: u8,
    pub enable_cloud_friend_add_application: u8,
    pub enable_cloud_team_join_action_info: u8,
    pub enable_conversation_incremental_sync_notify: u8,
    pub custom_client_type: u32,
    pub custom_tag: StringView,
    pub log_max_size: u32,
    pub log_reserve_days: u32,
    pub sdk_log_level: i32,
    pub customize_log_collection_directory: StringView,
    pub disable_app_nap: u8,
    pub enable_compass: u8,
    pub team_notification_badge: u8,
    pub reduce_unread_on_message_recall: u8,
    pub conversation_snapshot: u8,
    pub compass_data_endpoint: StringView,
    pub ab_test_endpoint: StringView,
}

#[repr(C)]
pub struct InitOption {
    pub appkey: StringView,
    pub app_data_path: StringView,
    pub basic_option: BasicOption,
    pub link_option: LinkOption,
    pub database_option: DatabaseOption,
    pub fcs_option: FcsOption,
    pub route_config: RouteConfig,
    pub private_server_option: *const PrivateServerOption,
    pub app_service_region: i32,
}
