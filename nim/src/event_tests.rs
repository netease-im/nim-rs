//! Verify every native callback feeds the matching owned event, in order.
use super::*;
use futures_util::{FutureExt, StreamExt};

macro_rules! check_events {
    ($listener:ident, $event:ident, $($field:ident($($arg:expr),*) => $variant:pat,)+) => {{
        let (tx, mut stream) = event_stream::channel::<$event>();
        let listener = $listener::events(tx);
        $(
            listener.$field.as_ref().unwrap()($($arg),*);
            assert!(matches!(stream.next().now_or_never(), Some(Some(Ok($variant)))), stringify!($field));
        )+
        drop(listener);
        assert!(matches!(stream.next().now_or_never(), Some(None)));
    }};
}

#[test]
fn ai_event_mapping() {
    let id = listener::next_id();
    let (sender, mut stream) = event_stream::channel();
    let _guard = listener::subscribe(&ai_service::LISTENERS, id, AIListener::events(sender));
    let callbacks = ai_service::ai_listener(std::ptr::from_ref(&id).cast_mut().cast());
    // SAFETY: all views and the registration ID outlive these synchronous calls.
    unsafe {
        callbacks.on_proxy_ai_model_call.unwrap()(
            sys::AIModelCallResult {
                code: 200,
                account_id: "bot".into(),
                request_id: "a".into(),
                content: std::ptr::null(),
                ai_rags: std::ptr::null(),
                timestamp: 0,
                ai_stream: 0,
                ai_stream_status: 0,
            },
            callbacks.user_data,
        );
        callbacks.on_proxy_ai_model_stream_call.unwrap()(
            sys::AIModelStreamCallResult {
                code: 200,
                account_id: "bot".into(),
                request_id: "b".into(),
                content: std::ptr::null(),
                ai_rags: std::ptr::null(),
                timestamp: 0,
            },
            callbacks.user_data,
        );
    }
    assert!(
        matches!(stream.next().now_or_never(), Some(Some(Ok(AIEvent::ProxyAIModelCall(reply)))) if reply.request_id == "a")
    );
    assert!(
        matches!(stream.next().now_or_never(), Some(Some(Ok(AIEvent::ProxyAIModelStreamCall(chunk)))) if chunk.request_id == "b")
    );
}

#[test]
fn chatroom_event_mapping() {
    check_events!(ChatroomListener, ChatroomEvent,
        on_receive_messages(&[Default::default()]) => ChatroomEvent::ReceiveMessages(..),
        on_chatroom_member_enter(&Default::default()) => ChatroomEvent::ChatroomMemberEnter(..),
        on_chatroom_member_exit("sample") => ChatroomEvent::ChatroomMemberExit(..),
        on_chatroom_member_role_updated(Default::default(), &Default::default()) => ChatroomEvent::ChatroomMemberRoleUpdated(..),
        on_chatroom_member_info_updated(&Default::default()) => ChatroomEvent::ChatroomMemberInfoUpdated(..),
        on_self_chat_banned_updated(Default::default()) => ChatroomEvent::SelfChatBannedUpdated(..),
        on_self_temp_chat_banned_updated(Default::default(), Default::default()) => ChatroomEvent::SelfTempChatBannedUpdated(..),
        on_chatroom_info_updated(&Default::default()) => ChatroomEvent::ChatroomInfoUpdated(..),
        on_chatroom_chat_banned_updated(Default::default()) => ChatroomEvent::ChatroomChatBannedUpdated(..),
        on_message_revoked_notification("sample", Default::default()) => ChatroomEvent::MessageRevokedNotification(..),
        on_chatroom_tags_updated(&[Default::default()]) => ChatroomEvent::ChatroomTagsUpdated(..),
        on_send_message(&Default::default()) => ChatroomEvent::SendMessage(..),
    );
}

#[test]
fn chatroom_queue_event_mapping() {
    check_events!(ChatroomQueueListener, ChatroomQueueEvent,
        on_chatroom_queue_offered(&Default::default()) => ChatroomQueueEvent::ChatroomQueueOffered(..),
        on_chatroom_queue_polled(&Default::default()) => ChatroomQueueEvent::ChatroomQueuePolled(..),
        on_chatroom_queue_dropped() => ChatroomQueueEvent::ChatroomQueueDropped,
        on_chatroom_queue_part_cleared(&[Default::default()]) => ChatroomQueueEvent::ChatroomQueuePartCleared(..),
        on_chatroom_queue_batch_updated(&[Default::default()]) => ChatroomQueueEvent::ChatroomQueueBatchUpdated(..),
        on_chatroom_queue_batch_offered(&[Default::default()]) => ChatroomQueueEvent::ChatroomQueueBatchOffered(..),
    );
}

#[test]
fn chatroom_client_event_mapping() {
    check_events!(ChatroomClientListener, ChatroomClientEvent,
        on_chatroom_status(Default::default(), Some(&Error::default())) => ChatroomClientEvent::ChatroomStatus(..),
        on_chatroom_entered() => ChatroomClientEvent::ChatroomEntered,
        on_chatroom_exited(Some(&Error::default())) => ChatroomClientEvent::ChatroomExited(..),
        on_chatroom_kicked(&Default::default()) => ChatroomClientEvent::ChatroomKicked(..),
    );
}

#[test]
fn conversation_event_mapping() {
    check_events!(ConversationListener, ConversationEvent,
        on_sync_started() => ConversationEvent::SyncStarted,
        on_sync_finished() => ConversationEvent::SyncFinished,
        on_sync_failed(&Default::default()) => ConversationEvent::SyncFailed(..),
        on_conversation_created(&Default::default()) => ConversationEvent::ConversationCreated(..),
        on_conversation_deleted(&[Default::default()]) => ConversationEvent::ConversationDeleted(..),
        on_conversation_changed(&[Default::default()]) => ConversationEvent::ConversationChanged(..),
        on_total_unread_count_changed(Default::default()) => ConversationEvent::TotalUnreadCountChanged(..),
        on_unread_count_changed_by_filter(&Default::default(), Default::default()) => ConversationEvent::UnreadCountChangedByFilter(..),
        on_conversation_read_time_updated("sample", Default::default()) => ConversationEvent::ConversationReadTimeUpdated(..),
    );
}

#[test]
fn conversation_group_event_mapping() {
    check_events!(ConversationGroupListener, ConversationGroupEvent,
        on_conversation_group_created(&Default::default()) => ConversationGroupEvent::ConversationGroupCreated(..),
        on_conversation_group_deleted("sample") => ConversationGroupEvent::ConversationGroupDeleted(..),
        on_conversation_group_changed(&Default::default()) => ConversationGroupEvent::ConversationGroupChanged(..),
        on_conversations_added_to_group("sample", &[Default::default()]) => ConversationGroupEvent::ConversationsAddedToGroup(..),
        on_conversations_removed_from_group("sample", &[Default::default()]) => ConversationGroupEvent::ConversationsRemovedFromGroup(..),
    );
}

#[test]
fn friend_event_mapping() {
    check_events!(FriendListener, FriendEvent,
        on_friend_added(&Default::default()) => FriendEvent::FriendAdded(..),
        on_friend_deleted("sample", Default::default()) => FriendEvent::FriendDeleted(..),
        on_friend_add_application(&Default::default()) => FriendEvent::FriendAddApplication(..),
        on_friend_add_rejected(&Default::default()) => FriendEvent::FriendAddRejected(..),
        on_friend_info_changed(&Default::default()) => FriendEvent::FriendInfoChanged(..),
    );
}

#[test]
fn local_conversation_event_mapping() {
    check_events!(LocalConversationListener, LocalConversationEvent,
        on_sync_started() => LocalConversationEvent::SyncStarted,
        on_sync_finished() => LocalConversationEvent::SyncFinished,
        on_sync_failed(&Default::default()) => LocalConversationEvent::SyncFailed(..),
        on_conversation_created(&Default::default()) => LocalConversationEvent::ConversationCreated(..),
        on_conversation_deleted(&[Default::default()]) => LocalConversationEvent::ConversationDeleted(..),
        on_conversation_changed(&[Default::default()]) => LocalConversationEvent::ConversationChanged(..),
        on_total_unread_count_changed(Default::default()) => LocalConversationEvent::TotalUnreadCountChanged(..),
        on_unread_count_changed_by_filter(&Default::default(), Default::default()) => LocalConversationEvent::UnreadCountChangedByFilter(..),
        on_conversation_read_time_updated("sample", Default::default()) => LocalConversationEvent::ConversationReadTimeUpdated(..),
    );
}

#[test]
fn login_event_mapping() {
    check_events!(LoginListener, LoginEvent,
        on_login_status(Default::default()) => LoginEvent::LoginStatus(..),
        on_login_failed(&Default::default()) => LoginEvent::LoginFailed(..),
        on_kicked_offline(&Default::default()) => LoginEvent::KickedOffline(..),
        on_login_client_changed(Default::default(), &[Default::default()]) => LoginEvent::LoginClientChanged(..),
    );
}

#[test]
fn login_detail_event_mapping() {
    check_events!(LoginDetailListener, LoginDetailEvent,
        on_connect_status(Default::default()) => LoginDetailEvent::ConnectStatus(..),
        on_disconnected(Some(&Error::default())) => LoginDetailEvent::Disconnected(..),
        on_connect_failed(&Default::default()) => LoginDetailEvent::ConnectFailed(..),
        on_data_sync(Default::default(), Default::default(), Some(&Error::default())) => LoginDetailEvent::DataSync(..),
        on_connect_quality(&Default::default()) => LoginDetailEvent::ConnectQuality(..),
    );
}

#[test]
fn message_event_mapping() {
    check_events!(MessageListener, MessageEvent,
        on_receive_messages(&[Default::default()]) => MessageEvent::ReceiveMessages(..),
        on_receive_p2p_message_read_receipts(&[Default::default()]) => MessageEvent::ReceiveP2PMessageReadReceipts(..),
        on_receive_team_message_read_receipts(&[Default::default()]) => MessageEvent::ReceiveTeamMessageReadReceipts(..),
        on_message_revoke_notifications(&[Default::default()]) => MessageEvent::MessageRevokeNotifications(..),
        on_message_pin_notification(&Default::default()) => MessageEvent::MessagePinNotification(..),
        on_message_quick_comment_notification(&Default::default()) => MessageEvent::MessageQuickCommentNotification(..),
        on_message_deleted_notifications(&[Default::default()]) => MessageEvent::MessageDeletedNotifications(..),
        on_clear_history_notifications(&[Default::default()]) => MessageEvent::ClearHistoryNotifications(..),
        on_send_message(&Default::default()) => MessageEvent::SendMessage(..),
        on_receive_messages_modified(&[Default::default()]) => MessageEvent::ReceiveMessagesModified(..),
    );
}

#[test]
fn notification_event_mapping() {
    check_events!(NotificationListener, NotificationEvent,
        on_receive_custom_notifications(&[Default::default()]) => NotificationEvent::ReceiveCustomNotifications(..),
        on_receive_broadcast_notifications(&[Default::default()]) => NotificationEvent::ReceiveBroadcastNotifications(..),
    );
}

#[test]
fn passthrough_event_mapping() {
    check_events!(PassthroughListener, PassthroughEvent,
        on_proxy_notify(&ProxyNotify { from_account_id: "bot".into(), body: "sample".into(), time: 1 }) => PassthroughEvent::ProxyNotify(..),
    );
}

#[test]
fn setting_event_mapping() {
    check_events!(SettingListener, SettingEvent,
        on_team_message_mute_mode_changed("sample", Default::default(), Default::default()) => SettingEvent::TeamMessageMuteModeChanged(..),
        on_p2p_message_mute_mode_changed("sample", Default::default()) => SettingEvent::P2PMessageMuteModeChanged(..),
        on_push_mobile_on_desktop_online(Default::default()) => SettingEvent::PushMobileOnDesktopOnline(..),
    );
}

#[test]
fn signalling_service_event_mapping() {
    check_events!(SignallingListener, SignallingServiceEvent,
        on_online_event(&Default::default()) => SignallingServiceEvent::OnlineEvent(..),
        on_offline_event(&[Default::default()]) => SignallingServiceEvent::OfflineEvent(..),
        on_multi_client_event(&Default::default()) => SignallingServiceEvent::MultiClientEvent(..),
        on_sync_room_info_list(&[Default::default()]) => SignallingServiceEvent::SyncRoomInfoList(..),
    );
}

#[test]
fn statistics_event_mapping() {
    check_events!(StatisticsListener, StatisticsEvent,
        on_database_exception(&Default::default()) => StatisticsEvent::DatabaseException(..),
        on_lbs_request_transaction(&Default::default()) => StatisticsEvent::LBSRequestTransaction(..),
        on_connect_record(&Default::default()) => StatisticsEvent::ConnectRecord(..),
    );
}

#[test]
fn subscribe_event_mapping() {
    check_events!(SubscribeListener, SubscribeEvent,
        on_user_status_changed(&[Default::default()]) => SubscribeEvent::UserStatusChanged(..),
    );
}

#[test]
fn team_event_mapping() {
    check_events!(TeamListener, TeamEvent,
        on_sync_started() => TeamEvent::SyncStarted,
        on_sync_finished() => TeamEvent::SyncFinished,
        on_sync_failed(&Default::default()) => TeamEvent::SyncFailed(..),
        on_team_created(&Default::default()) => TeamEvent::TeamCreated(..),
        on_team_dismissed(&Default::default()) => TeamEvent::TeamDismissed(..),
        on_team_joined(&Default::default()) => TeamEvent::TeamJoined(..),
        on_team_left(&Default::default(), Default::default()) => TeamEvent::TeamLeft(..),
        on_team_info_updated(&Default::default()) => TeamEvent::TeamInfoUpdated(..),
        on_team_member_joined(&[Default::default()]) => TeamEvent::TeamMemberJoined(..),
        on_team_member_kicked("sample", &[Default::default()]) => TeamEvent::TeamMemberKicked(..),
        on_team_member_left(&[Default::default()]) => TeamEvent::TeamMemberLeft(..),
        on_team_member_info_updated(&[Default::default()]) => TeamEvent::TeamMemberInfoUpdated(..),
        on_receive_team_join_action_info(&Default::default()) => TeamEvent::ReceiveTeamJoinActionInfo(..),
    );
}

#[test]
fn topic_event_mapping() {
    check_events!(TopicListener, TopicEvent,
        on_topic_added(&Default::default()) => TopicEvent::TopicAdded(..),
        on_topics_removed(&[Default::default()]) => TopicEvent::TopicsRemoved(..),
        on_topic_updated(&Default::default()) => TopicEvent::TopicUpdated(..),
    );
}

#[test]
fn user_event_mapping() {
    check_events!(UserListener, UserEvent,
        on_user_profile_changed(&[Default::default()]) => UserEvent::UserProfileChanged(..),
        on_block_list_added(&Default::default()) => UserEvent::BlockListAdded(..),
        on_block_list_removed("sample") => UserEvent::BlockListRemoved(..),
    );
}
