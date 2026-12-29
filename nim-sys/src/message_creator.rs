use crate::*;

bridge_api! {
    pub fn nim_message_creator_release_message(message: *mut Message);
    pub fn nim_chatroom_message_creator_release_message(message: *mut ChatroomMessage);

    pub fn nim_message_creator_create_text_message(
        text: StringView,
        result: *mut *mut Message,
    ) -> Error;
    pub fn nim_message_creator_create_image_message(
        path: StringView,
        name: StringView,
        scene_name: StringView,
        width: u32,
        height: u32,
        result: *mut *mut Message,
    ) -> Error;
    pub fn nim_message_creator_create_audio_message(
        path: StringView,
        name: StringView,
        scene_name: StringView,
        duration: u32,
        result: *mut *mut Message,
    ) -> Error;
    pub fn nim_message_creator_create_video_message(
        path: StringView,
        name: StringView,
        scene_name: StringView,
        duration: u32,
        width: u32,
        height: u32,
        result: *mut *mut Message,
    ) -> Error;
    pub fn nim_message_creator_create_file_message(
        path: StringView,
        name: StringView,
        scene_name: StringView,
        result: *mut *mut Message,
    ) -> Error;
    pub fn nim_message_creator_create_location_message(
        latitude: f64,
        longitude: f64,
        address: StringView,
        result: *mut *mut Message,
    ) -> Error;
    pub fn nim_message_creator_create_custom_message(
        text: StringView,
        raw_attachment: StringView,
        result: *mut *mut Message,
    ) -> Error;
    pub fn nim_message_creator_create_custom_message_with_attachment(
        raw_attachment: StringView,
        sub_type: i32,
        result: *mut *mut Message,
    ) -> Error;
    pub fn nim_message_creator_create_tips_message(
        text: StringView,
        result: *mut *mut Message,
    ) -> Error;
    pub fn nim_message_creator_create_forward_message(
        message: *const Message,
        result: *mut *mut Message,
    ) -> Error;
    pub fn nim_message_creator_create_call_message(
        call_type: i32,
        channel_id: StringView,
        status: i32,
        durations: MessageCallDurationList,
        text: StringView,
        result: *mut *mut Message,
    ) -> Error;
    pub fn nim_chatroom_message_creator_create_text_message(
        text: StringView,
        result: *mut *mut ChatroomMessage,
    ) -> Error;
    pub fn nim_chatroom_message_creator_create_image_message(
        path: StringView,
        name: StringView,
        scene_name: StringView,
        width: u32,
        height: u32,
        result: *mut *mut ChatroomMessage,
    ) -> Error;
    pub fn nim_chatroom_message_creator_create_audio_message(
        path: StringView,
        name: StringView,
        scene_name: StringView,
        duration: u32,
        result: *mut *mut ChatroomMessage,
    ) -> Error;
    pub fn nim_chatroom_message_creator_create_video_message(
        path: StringView,
        name: StringView,
        scene_name: StringView,
        duration: u32,
        width: u32,
        height: u32,
        result: *mut *mut ChatroomMessage,
    ) -> Error;
    pub fn nim_chatroom_message_creator_create_file_message(
        path: StringView,
        name: StringView,
        scene_name: StringView,
        result: *mut *mut ChatroomMessage,
    ) -> Error;
    pub fn nim_chatroom_message_creator_create_location_message(
        latitude: f64,
        longitude: f64,
        address: StringView,
        result: *mut *mut ChatroomMessage,
    ) -> Error;
    pub fn nim_chatroom_message_creator_create_custom_message(
        raw_attachment: StringView,
        result: *mut *mut ChatroomMessage,
    ) -> Error;
    pub fn nim_chatroom_message_creator_create_custom_message_with_attachment(
        raw_attachment: StringView,
        sub_type: i32,
        result: *mut *mut ChatroomMessage,
    ) -> Error;
    pub fn nim_chatroom_message_creator_create_tips_message(
        text: StringView,
        result: *mut *mut ChatroomMessage,
    ) -> Error;
    pub fn nim_chatroom_message_creator_create_forward_message(
        message: *const ChatroomMessage,
        result: *mut *mut ChatroomMessage,
    ) -> Error;
}
