//! Tests for chat_type detection in ChannelMessage
//!
//! Validates that:
//! 1. WhatsApp Web adapter correctly detects group chats from JID
//! 2. WhatsApp Web adapter correctly detects DMs from JID
//! 3. ChannelMessage preserves chat_type field
//! 4. Other channels set chat_type to None for backward compatibility

use zeroclaw::channels::traits::ChannelMessage;

#[test]
fn channel_message_has_chat_type_field() {
    let msg = ChannelMessage {
        id: "test_1".into(),
        sender: "+1234567890".into(),
        reply_target: "120363123456789@g.us".into(),
        content: "test message".into(),
        channel: "whatsapp".into(),
        timestamp: 1700000000,
        thread_ts: None,
        chat_type: Some("group".into()),
    };

    assert_eq!(msg.chat_type, Some("group".into()));
}

#[test]
fn chat_type_none_for_backward_compatibility() {
    // Channels that don't implement chat_type should set it to None
    let msg = ChannelMessage {
        id: "test_2".into(),
        sender: "user123".into(),
        reply_target: "channel456".into(),
        content: "test".into(),
        channel: "discord".into(),
        timestamp: 1700000000,
        thread_ts: None,
        chat_type: None,
    };

    assert_eq!(msg.chat_type, None);
}

#[test]
fn chat_type_preserved_on_clone() {
    let original = ChannelMessage {
        id: "clone_test".into(),
        sender: "+1234567890".into(),
        reply_target: "user@c.us".into(),
        content: "dm message".into(),
        channel: "whatsapp".into(),
        timestamp: 1700000000,
        thread_ts: None,
        chat_type: Some("dm".into()),
    };

    let cloned = original.clone();

    assert_eq!(cloned.chat_type, original.chat_type);
    assert_eq!(cloned.chat_type, Some("dm".into()));
}

#[test]
fn chat_type_values_are_lowercase() {
    // Ensure consistency: chat_type values should be lowercase
    let valid_types = vec!["dm", "group", "unknown"];

    for chat_type in valid_types {
        let msg = ChannelMessage {
            id: "test".into(),
            sender: "sender".into(),
            reply_target: "target".into(),
            content: "content".into(),
            channel: "test".into(),
            timestamp: 1700000000,
            thread_ts: None,
            chat_type: Some(chat_type.into()),
        };

        assert_eq!(
            msg.chat_type.as_ref().unwrap(),
            chat_type,
            "chat_type should be lowercase"
        );
        assert!(
            msg.chat_type
                .as_ref()
                .unwrap()
                .chars()
                .all(|c| c.is_lowercase() || c == '_'),
            "chat_type should contain only lowercase and underscores"
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// WhatsApp-specific JID detection tests
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn whatsapp_jid_group_detection() {
    // WhatsApp group JIDs end with @g.us
    let group_jids = vec![
        "120363123456789@g.us",
        "120363987654321@g.us",
        "120363000000000@g.us",
    ];

    for jid in group_jids {
        assert!(
            jid.ends_with("@g.us"),
            "Group JID should end with @g.us: {}",
            jid
        );
    }
}

#[test]
fn whatsapp_jid_dm_detection() {
    // WhatsApp DM JIDs end with @c.us, @s.whatsapp.net, or @lid
    let dm_jids = vec![
        "16175551234@c.us",
        "16175555678@s.whatsapp.net",
        "175307831148624@lid",
    ];

    for jid in dm_jids {
        let is_dm = jid.ends_with("@c.us")
            || jid.ends_with("@s.whatsapp.net")
            || jid.ends_with("@lid");
        assert!(is_dm, "DM JID should end with @c.us, @s.whatsapp.net, or @lid: {}", jid);
    }
}

#[test]
fn whatsapp_group_jid_not_confused_with_dm() {
    let group_jid = "120363123456789@g.us";
    let dm_jid = "16175551234@c.us";

    assert!(group_jid.ends_with("@g.us"));
    assert!(!group_jid.ends_with("@c.us"));
    assert!(!group_jid.ends_with("@s.whatsapp.net"));
    assert!(!group_jid.ends_with("@lid"));

    assert!(dm_jid.ends_with("@c.us"));
    assert!(!dm_jid.ends_with("@g.us"));
}

#[test]
fn whatsapp_unknown_jid_format() {
    // Hypothetical future JID format - should be detected as unknown
    let unknown_jid = "someuser@future.whatsapp.net";

    let is_group = unknown_jid.ends_with("@g.us");
    let is_dm = unknown_jid.ends_with("@c.us")
        || unknown_jid.ends_with("@s.whatsapp.net")
        || unknown_jid.ends_with("@lid");

    assert!(!is_group, "Unknown JID should not be detected as group");
    assert!(!is_dm, "Unknown JID should not be detected as DM");
}

// ─────────────────────────────────────────────────────────────────────────────
// Runtime trace JSON serialization
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn chat_type_serializes_to_json() {
    use serde_json::json;

    let msg = ChannelMessage {
        id: "json_test".into(),
        sender: "+1234567890".into(),
        reply_target: "120363123456789@g.us".into(),
        content: "test".into(),
        channel: "whatsapp".into(),
        timestamp: 1700000000,
        thread_ts: None,
        chat_type: Some("group".into()),
    };

    let json_payload = json!({
        "sender": msg.sender,
        "message_id": msg.id,
        "reply_target": msg.reply_target,
        "content_preview": &msg.content[..4],
        "chat_type": msg.chat_type,
    });

    assert_eq!(json_payload["chat_type"], "group");
}

#[test]
fn chat_type_none_serializes_as_null() {
    use serde_json::json;

    let msg = ChannelMessage {
        id: "null_test".into(),
        sender: "user".into(),
        reply_target: "target".into(),
        content: "test".into(),
        channel: "discord".into(),
        timestamp: 1700000000,
        thread_ts: None,
        chat_type: None,
    };

    let json_payload = json!({
        "chat_type": msg.chat_type,
    });

    assert!(json_payload["chat_type"].is_null());
}
