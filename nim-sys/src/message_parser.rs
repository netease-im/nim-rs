use crate::*;
use std::ffi::c_void;

bridge_api! {
    pub fn nim_message_service_register_custom_attachment_parser(
        parser: Option<
            unsafe extern "C" fn(StringView, i32, *mut MessageParserResult, *mut c_void),
        >,
        release: Option<unsafe extern "C" fn(*mut c_void)>,
        handle: *mut *mut MessageCustomAttachmentParserHandle,
        user_data: *mut c_void,
    ) -> Error;
    pub fn nim_message_service_unregister_custom_attachment_parser(
        handle: *const MessageCustomAttachmentParserHandle,
    ) -> Error;
    pub fn nim_message_service_release_custom_attachment_parser(
        handle: *mut MessageCustomAttachmentParserHandle,
    );
    pub fn nim_chatroom_service_register_custom_attachment_parser(
        instance_id: u32,
        parser: Option<
            unsafe extern "C" fn(StringView, i32, *mut MessageParserResult, *mut c_void),
        >,
        release: Option<unsafe extern "C" fn(*mut c_void)>,
        handle: *mut *mut ChatroomMessageCustomAttachmentParserHandle,
        user_data: *mut c_void,
    ) -> Error;
    pub fn nim_chatroom_service_unregister_custom_attachment_parser(
        instance_id: u32,
        handle: *const ChatroomMessageCustomAttachmentParserHandle,
    ) -> Error;
    pub fn nim_chatroom_service_release_custom_attachment_parser(
        handle: *mut ChatroomMessageCustomAttachmentParserHandle,
    );
    pub fn nim_message_service_set_parser_result(
        result: *mut MessageParserResult,
        value: StringView,
    );
    pub fn nim_message_service_set_message_filter(
        filter: Option<unsafe extern "C" fn(*const Message, *mut c_void) -> u8>,
        release: Option<unsafe extern "C" fn(*mut c_void)>,
        user_data: *mut c_void,
    ) -> Error;
}
