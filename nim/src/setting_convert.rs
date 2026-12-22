use crate::*;
impl DndConfig {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::DndConfig {
        sys::DndConfig {
            show_detail: u8::from(self.show_detail),
            dnd_on: u8::from(self.dnd_on),
            from_h: self.from_h,
            from_m: self.from_m,
            to_h: self.to_h,
            to_m: self.to_m,
        }
    }
    pub(crate) unsafe fn from_raw(raw: &sys::DndConfig) -> Self {
        Self {
            show_detail: raw.show_detail != 0,
            dnd_on: raw.dnd_on != 0,
            from_h: raw.from_h,
            from_m: raw.from_m,
            to_h: raw.to_h,
            to_m: raw.to_m,
        }
    }
}
