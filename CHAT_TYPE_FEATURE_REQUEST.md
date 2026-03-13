# [Feature Request] Expose `chat_type` metadata in ChannelMessage for DM vs Group awareness

## Summary

Add a `chat_type` field to `ChannelMessage` so agents can distinguish between direct messages (DMs) and group chats, enabling context-aware behavior and security policies.

## Motivation

### Security Use Case
Agents need to restrict sensitive operations (admin commands, personal data queries) to DMs only, while allowing general Q&A in group chats. Without `chat_type`, there's no reliable way to enforce this boundary.

**Example scenario:**
- Coach assistant responds to roster queries in DMs
- In group chats, it refuses sensitive requests and suggests "DM me for that"

### UX Use Case
Different response styles for different contexts:
- **DMs**: Detailed, conversational, ask follow-up questions
- **Groups**: Concise, on-topic, avoid clutter

### Relation to Issue #2460
Issue #2460 addresses **sender identity** in group chats (currently missing from LLM context). This feature request is complementary but distinct:
- #2460: "Who sent this message?" (within groups)
- This request: "Is this a DM or a group?" (chat context type)

Both are needed for full multi-user agent deployments.

## Proposed Solution

### Add `chat_type` field to `ChannelMessage`

```rust
pub struct ChannelMessage {
    pub id: String,
    pub sender: String,
    pub reply_target: String,
    pub content: String,
    pub channel: String,
    pub timestamp: u64,
    pub thread_ts: Option<String>,
    pub chat_type: Option<String>, // NEW: "dm", "group", "channel", "unknown"
}
```

### Channel-specific detection

Each channel adapter populates `chat_type` based on platform conventions:

| Channel | DM Detection | Group Detection |
|---------|--------------|-----------------|
| WhatsApp | `@c.us`, `@s.whatsapp.net`, `@lid` | `@g.us` |
| Telegram | `chat.type == "private"` | `chat.type == "group"` or `"supergroup"` |
| Discord | DM channel type | Guild channel type |
| Slack | No channel prefix | Channel prefix |
| Signal | 1:1 conversation | Group conversation |

### Minimal implementation (WhatsApp Web example)

```rust
let chat_type = if chat.ends_with("@g.us") {
    Some("group")
} else if chat.ends_with("@c.us") || chat.ends_with("@s.whatsapp.net") {
    Some("dm")
} else {
    Some("unknown")
};

tx.send(ChannelMessage {
    // ... existing fields
    chat_type: Some(chat_type.to_string()),
}).await?;
```

## Alternatives Considered

1. **Infer from `reply_target` format** — Platform-specific, fragile, requires agent logic
2. **Prepend to message content** — Pollutes LLM context, not machine-readable
3. **System prompt injection** — Not available in all flows, harder to audit

## Implementation Notes

- **Backward compatibility**: `Option<String>` allows existing code to set `None`
- **Incremental rollout**: Channels can implement incrementally (start with WhatsApp/Telegram)
- **Runtime trace**: Already logged in `channel_message_inbound` events

## Acceptance Criteria

- [ ] `ChannelMessage` has `chat_type: Option<String>` field
- [ ] WhatsApp Web adapter populates `chat_type` ("dm" | "group")
- [ ] Telegram adapter populates `chat_type`
- [ ] Runtime trace includes `chat_type` in inbound message events
- [ ] Documentation updated with examples

## Related Issues

- #2460 — Group chat sender identity missing from LLM context (complementary)

## Community Interest

This feature enables:
- Family/household agents with parent/child permission boundaries
- Team assistants with public vs private command scopes
- Multi-tenant deployments with workspace isolation
