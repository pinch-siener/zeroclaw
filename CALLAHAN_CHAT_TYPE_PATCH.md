# Callahan Chat Type Patch for ZeroClaw

## What This Patch Does

Adds `chat_type` metadata to ZeroClaw's `ChannelMessage` struct, allowing Callahan to distinguish between DM and group chat messages.

## Changes Made

### 1. `src/channels/traits.rs`
Added `chat_type: Option<String>` field to `ChannelMessage`:
```rust
pub struct ChannelMessage {
    // ... existing fields
    pub chat_type: Option<String>, // "dm", "group", or "unknown"
}
```

### 2. `src/channels/whatsapp_web.rs`
Detect chat type from WhatsApp JID format:
```rust
let chat_type = if chat.ends_with("@g.us") {
    Some("group".to_string())
} else if chat.ends_with("@c.us") || chat.ends_with("@s.whatsapp.net") || chat.ends_with("@lid") {
    Some("dm".to_string())
} else {
    Some("unknown".to_string())
};
```

### 3. All other channel adapters
Set `chat_type: None` for backward compatibility (can be implemented per-channel later).

## Installation

### Option 1: Use Patched Binary (Recommended)

Once the build completes:

```bash
# Backup current zeroclaw
sudo mv /opt/homebrew/bin/zeroclaw /opt/homebrew/bin/zeroclaw.bak

# Install patched version
sudo cp ~/clawd/projects/zeroclaw/target/release/zeroclaw /opt/homebrew/bin/zeroclaw

# Verify
zeroclaw --version  # Should show local build
```

### Option 2: Build from Source Yourself

```bash
cd ~/clawd/projects/zeroclaw
cargo build --release --features whatsapp-web
sudo cp target/release/zeroclaw /opt/homebrew/bin/zeroclaw
```

## Testing

1. Restart Callahan's ZeroClaw daemon:
```bash
cd ~/clawd/projects/tech-support-assistant/callahan-zeroclaw
zeroclaw daemon stop
zeroclaw daemon --workspace workspace
```

2. Send a DM and a group message to Callahan

3. Check runtime trace:
```bash
tail -f workspace/state/runtime-trace.jsonl | jq 'select(.event_type == "channel_message_inbound")'
```

You should see:
```json
{
  "event_type": "channel_message_inbound",
  "channel": "whatsapp",
  "payload": {
    "chat_type": "dm",  // or "group"
    "sender": "+1234567890",
    // ... other fields
  }
}
```

## Using chat_type in Callahan

Update `workspace/SOUL.md` or `workspace/CLAUDE.md`:

```markdown
## Context Awareness

You have access to `chat_type` metadata for every message:
- `"dm"`: Direct message (1:1 conversation)
- `"group"`: Group chat
- `"unknown"`: Unable to determine

**Behavior rules:**
- In groups: Keep responses brief, avoid sensitive info
- In DMs: Provide detailed answers, ask follow-ups
- Roster/schedule changes: DM-only
```

## Rollback

If something breaks:

```bash
sudo mv /opt/homebrew/bin/zeroclaw.bak /opt/homebrew/bin/zeroclaw
```

Then reinstall official version:
```bash
brew reinstall zeroclaw
```

## Upstreaming

Feature request drafted at: `~/clawd/projects/zeroclaw/CHAT_TYPE_FEATURE_REQUEST.md`

To file the issue:
1. Go to https://github.com/zeroclaw-labs/zeroclaw/issues/new
2. Paste contents of `CHAT_TYPE_FEATURE_REQUEST.md`
3. Add label: `enhancement`
4. Submit

## Notes

- This patch is minimal (~10 lines of actual logic)
- Survives ZeroClaw internal updates (only touches data structure)
- Will need reapplication on `brew upgrade zeroclaw` (tracked in issue #2460)
- Consider automating with post-install hook if this becomes recurring
