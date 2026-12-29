use crate::*;
use std::ffi::c_void;
bridge_api! {
    pub fn nim_message_service_add_message_listener(
        listener: *const crate::MessageListener,
        handle: *mut *mut crate::MessageListenerHandle,
    ) -> crate::Error;
    pub fn nim_message_service_remove_message_listener(
        handle: *const crate::MessageListenerHandle,
    ) -> crate::Error;
    pub fn nim_message_service_release_message_listener(handle: *mut crate::MessageListenerHandle);
    pub fn nim_message_service_send_message(
        message: *const Message,
        conversation_id: StringView,
        params: *const SendMessageParams,
        success: Option<unsafe extern "C" fn(*const crate::SendMessageResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        progress: Option<unsafe extern "C" fn(u32, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_reply_message(
        message: *const Message,
        reply_message: *const Message,
        params: *const SendMessageParams,
        success: Option<unsafe extern "C" fn(*const crate::SendMessageResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        progress: Option<unsafe extern "C" fn(u32, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_modify_message(
        message: *const Message,
        params: *const ModifyMessageParams,
        success: Option<unsafe extern "C" fn(*const crate::ModifyMessageResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_revoke_message(
        message: *const Message,
        params: *const MessageRevokeParams,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_get_message_list(
        option: *const MessageListOption,
        success: Option<unsafe extern "C" fn(*const crate::MessageList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_get_message_list_ex(
        option: *const MessageListOption,
        success: Option<unsafe extern "C" fn(*const crate::MessageListResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_get_cloud_message_list(
        option: *const CloudMessageListOption,
        success: Option<unsafe extern "C" fn(*const crate::MessageListResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_get_message_list_by_ids(
        message_client_ids: StringList,
        success: Option<unsafe extern "C" fn(*const crate::MessageList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_get_message_list_by_refers(
        message_refers: MessageReferList,
        success: Option<unsafe extern "C" fn(*const crate::MessageList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_get_thread_message_list(
        thread_message_list_option: *const ThreadMessageListOption,
        success: Option<unsafe extern "C" fn(*const crate::ThreadMessageListResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_get_local_thread_message_list(
        message_refer: *const MessageRefer,
        success: Option<unsafe extern "C" fn(*const crate::ThreadMessageListResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_delete_message(
        message: *const Message,
        server_extension: StringView,
        only_delete_local: u8,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_delete_messages(
        messages: MessageList,
        server_extension: StringView,
        only_delete_local: u8,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_clear_history_message(
        option: *const ClearHistoryMessageOption,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_clear_local_message(
        params: *const ClearLocalMessageParams,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_update_message_local_extension(
        message: *const Message,
        local_extension: StringView,
        success: Option<unsafe extern "C" fn(*const crate::Message, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_insert_message_to_local(
        message: *const Message,
        conversation_id: StringView,
        sender_id: StringView,
        create_time: u64,
        success: Option<unsafe extern "C" fn(*const crate::Message, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_insert_message_to_local_ex(
        message: *const Message,
        params: *const MessageInsertParams,
        success: Option<unsafe extern "C" fn(*const crate::Message, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_update_local_message(
        message: *const Message,
        params: *const UpdateLocalMessageParams,
        success: Option<unsafe extern "C" fn(*const crate::Message, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_translate_text(
        params: *const TextTranslateParams,
        success: Option<unsafe extern "C" fn(*const crate::TextTranslationResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_pin_message(
        message: *const Message,
        server_extension: StringView,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_unpin_message(
        message_refer: *const MessageRefer,
        server_extension: StringView,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_update_pin_message(
        message: *const Message,
        server_extension: StringView,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_get_pinned_message_list(
        conversation_id: StringView,
        success: Option<unsafe extern "C" fn(*const crate::MessagePinList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_add_quick_comment(
        message: *const Message,
        index: u64,
        server_extension: StringView,
        push_config: *const MessageQuickCommentPushConfig,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_remove_quick_comment(
        message_refer: *const MessageRefer,
        index: u32,
        server_extension: StringView,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_get_quick_comment_list(
        messages: MessageList,
        success: Option<
            unsafe extern "C" fn(*const crate::StringMessageQuickCommentListMap, *mut c_void),
        >,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_add_collection(
        params: *const AddCollectionParams,
        success: Option<unsafe extern "C" fn(*const crate::Collection, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_remove_collections(
        collections: CollectionList,
        success: Option<unsafe extern "C" fn(u32, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_update_collection_extension(
        collection: *const Collection,
        server_extension: StringView,
        success: Option<unsafe extern "C" fn(*const crate::Collection, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_get_collection_list_by_option(
        option: *const CollectionOption,
        success: Option<unsafe extern "C" fn(*const crate::CollectionList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_get_collection_list_ex_by_option(
        option: *const CollectionOption,
        success: Option<unsafe extern "C" fn(*const crate::CollectionListResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_send_p2p_message_receipt(
        message: *const Message,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_get_p2p_message_receipt(
        conversation_id: StringView,
        success: Option<unsafe extern "C" fn(*const crate::P2PMessageReadReceipt, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_is_peer_read(
        message: *const Message,
        result: *mut u8,
    ) -> crate::Error;
    pub fn nim_message_service_send_team_message_receipts(
        messages: MessageList,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_get_team_message_receipts(
        messages: MessageList,
        success: Option<
            unsafe extern "C" fn(*const crate::TeamMessageReadReceiptList, *mut c_void),
        >,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_get_team_message_receipt_detail(
        message: *const Message,
        member_account_ids: StringSet,
        success: Option<
            unsafe extern "C" fn(*const crate::TeamMessageReadReceiptDetail, *mut c_void),
        >,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_voice_to_text(
        params: *const VoiceToTextParams,
        success: Option<unsafe extern "C" fn(crate::StringView, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_cancel_message_attachment_upload(
        message: *const Message,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_search_cloud_messages(
        params: *const MessageSearchParams,
        success: Option<unsafe extern "C" fn(*const crate::MessageList, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_search_cloud_messages_ex(
        params: *const MessageSearchExParams,
        success: Option<unsafe extern "C" fn(*const crate::MessageSearchResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_search_local_messages(
        params: *const MessageSearchExParams,
        success: Option<unsafe extern "C" fn(*const crate::MessageSearchResult, *mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_stop_ai_stream_message(
        message: *const Message,
        params: *const MessageAIStreamStopParams,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_regen_ai_message(
        message: *const Message,
        params: *const MessageAIRegenParams,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
    pub fn nim_message_service_clear_roaming_message(
        conversation_ids: StringList,
        success: Option<unsafe extern "C" fn(*mut c_void)>,
        failure: Option<unsafe extern "C" fn(*const crate::Error, *mut c_void)>,
        user_data: *mut c_void,
    );
}
