#!/bin/bash
# Test script to verify chat_type patch

echo "🔍 Testing ZeroClaw chat_type patch..."
echo ""

# Start Callahan in background
echo "1. Starting Callahan daemon..."
cd ~/clawd/projects/tech-support-assistant/callahan-zeroclaw/workspace
zeroclaw daemon > /tmp/zeroclaw-test.log 2>&1 &
DAEMON_PID=$!
echo "   Started (PID $DAEMON_PID)"

# Wait for startup
sleep 5

# Check if it's running
if ! ps -p $DAEMON_PID > /dev/null; then
  echo "❌ Daemon failed to start. Check logs:"
  cat /tmp/zeroclaw-test.log
  exit 1
fi

echo "   ✅ Daemon running"
echo ""

# Monitor runtime trace for chat_type field
echo "2. Monitoring runtime trace for chat_type..."
echo "   Send a WhatsApp message to Callahan (929-434-2480) now!"
echo "   Watching: state/runtime-trace.jsonl"
echo ""

# Tail and filter for chat_type
timeout 60 tail -f state/runtime-trace.jsonl 2>/dev/null | while read line; do
  if echo "$line" | jq -e '.event_type == "channel_message_inbound"' > /dev/null 2>&1; then
    echo "📨 Inbound message detected:"
    echo "$line" | jq '{event: .event_type, channel: .channel, chat_type: .payload.chat_type, sender: .payload.sender}'
    
    CHAT_TYPE=$(echo "$line" | jq -r '.payload.chat_type // "NOT_SET"')
    if [ "$CHAT_TYPE" = "NOT_SET" ] || [ "$CHAT_TYPE" = "null" ]; then
      echo "❌ chat_type field missing or null!"
      echo "   This means the patch didn't work."
    else
      echo "✅ chat_type detected: $CHAT_TYPE"
      echo "   Patch is working!"
    fi
    break
  fi
done

# Cleanup
echo ""
echo "3. Stopping daemon..."
kill $DAEMON_PID 2>/dev/null
echo "   ✅ Stopped"
echo ""
echo "Test complete. Check logs at: ~/clawd/projects/tech-support-assistant/callahan-zeroclaw/workspace/state/runtime-trace.jsonl"
