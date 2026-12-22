use crate::*;
impl ChatroomQueueOfferParams {
    pub(crate) fn to_raw(&self, _inputs: &Inputs) -> sys::ChatroomQueueOfferParams {
        sys::ChatroomQueueOfferParams {
            element_key: self.element_key.as_str().into(),
            element_value: self.element_value.as_str().into(),
            transient: u8::from(self.transient),
            element_owner_account_id: optional_view(self.element_owner_account_id.as_deref()),
        }
    }
}
