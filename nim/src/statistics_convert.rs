use crate::*;
impl DatabaseInfo {
    pub(crate) unsafe fn from_raw(raw: &sys::DatabaseInfo) -> Self {
        Self {
            path: text(raw.path),
            name: text(raw.name),
            size: raw.size,
        }
    }
}
impl LbsResponse {
    pub(crate) unsafe fn from_raw(raw: &sys::LbsResponse) -> Self {
        Self {
            name: text(raw.name),
            lbs: text(raw.lbs),
            backup: text(raw.backup),
            nos: text(raw.nos),
            default_link: slice(raw.default_link.data, raw.default_link.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
            httpdns: slice(raw.httpdns.data, raw.httpdns.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
            nosdl: slice(raw.nosdl.data, raw.nosdl.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
            link: slice(raw.link.data, raw.link.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
            weblink: slice(raw.weblink.data, raw.weblink.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
            quiclink: slice(raw.quiclink.data, raw.quiclink.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
            tlslink: slice(raw.tlslink.data, raw.tlslink.len)
                .iter()
                .map(|v| text(*v))
                .collect(),
        }
    }
}
impl LbsRecord {
    pub(crate) unsafe fn from_raw(raw: &sys::LbsRecord) -> Self {
        Self {
            code: raw.code,
            duration: raw.duration,
            response: raw.response.as_ref().map(|v| LbsResponse::from_raw(v)),
            index: raw.index,
            message: text(raw.message),
            request_time: raw.request_time,
            request_url: text(raw.request_url),
            use_http_dns: raw.use_http_dns != 0,
        }
    }
}
impl LbsTransaction {
    pub(crate) unsafe fn from_raw(raw: &sys::LbsTransaction) -> Self {
        Self {
            start_time: raw.start_time,
            end_time: raw.end_time,
            succeed: raw.succeed != 0,
            records: slice(raw.records.data, raw.records.len)
                .iter()
                .map(|v| LbsRecord::from_raw(v))
                .collect(),
        }
    }
}
impl ConnectionErrorDetail {
    pub(crate) unsafe fn from_raw(raw: &sys::ConnectionErrorDetail) -> Self {
        Self {
            code: raw.code.as_ref().map(|v| *v),
            description: text(raw.description),
        }
    }
}
impl ConnectionInfo {
    pub(crate) unsafe fn from_raw(raw: &sys::ConnectionInfo) -> Self {
        Self {
            r#type: ConnectionType::from(raw.r#type),
            family: AddressFamily::from(raw.family),
            target: text(raw.target),
            ip_address: text(raw.ip_address),
            tls_verify_hostname: optional_text(raw.tls_verify_hostname),
            code: raw.code,
            error_detail: raw
                .error_detail
                .as_ref()
                .map(|v| ConnectionErrorDetail::from_raw(v)),
        }
    }
}
