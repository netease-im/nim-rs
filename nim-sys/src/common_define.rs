#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct StringView {
    pub data: *const u8,
    pub len: usize,
}

impl From<&str> for StringView {
    fn from(s: &str) -> Self {
        Self {
            data: s.as_ptr(),
            len: s.len(),
        }
    }
}

#[repr(C)]
pub struct StringPair {
    pub key: StringView,
    pub value: StringView,
}

#[repr(C)]
pub struct StringMap {
    pub data: *const StringPair,
    pub len: usize,
}

#[repr(C)]
pub struct Error {
    pub code: u32,
    pub desc: StringView,
    pub detail: StringMap,
}

#[repr(C)]
pub struct StringList {
    pub data: *const StringView,
    pub len: usize,
}

impl From<&[StringView]> for StringList {
    fn from(items: &[StringView]) -> Self {
        Self {
            data: items.as_ptr(),
            len: items.len(),
        }
    }
}

#[repr(C)]
pub struct RouteConfig {
    pub route_enabled: u8,
    pub route_environment: StringView,
}
