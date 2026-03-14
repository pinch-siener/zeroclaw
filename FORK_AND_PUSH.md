# Fork and Push Instructions

## 1. Create Fork on GitHub

Go to: https://github.com/zeroclaw-labs/zeroclaw

Click **Fork** button (top right) → Create fork under your account (pinch-siener or gsiener)

## 2. Add Fork as Remote

```bash
cd ~/clawd/projects/zeroclaw

# Add your fork as a remote (replace USERNAME with your GitHub username)
git remote add fork git@github.com:USERNAME/zeroclaw.git

# Verify
git remote -v
# Should show:
#   origin  https://github.com/zeroclaw-labs/zeroclaw.git (fetch)
#   origin  https://github.com/zeroclaw-labs/zeroclaw.git (push)
#   fork    git@github.com:USERNAME/zeroclaw.git (fetch)
#   fork    git@github.com:USERNAME/zeroclaw.git (push)
```

## 3. Create Feature Branch

```bash
# Create and switch to feature branch
git checkout -b feat/chat-type-detection

# Verify you're on the branch
git branch
# Should show:
# * feat/chat-type-detection
#   master
```

## 4. Push to Your Fork

```bash
git push fork feat/chat-type-detection
```

## 5. Open Pull Request (Optional)

If you want to contribute this upstream:

1. Go to your fork: `https://github.com/USERNAME/zeroclaw`
2. Click "Compare & pull request"
3. Base repository: `zeroclaw-labs/zeroclaw` base: `master`
4. Head repository: `USERNAME/zeroclaw` compare: `feat/chat-type-detection`
5. Title: `feat: add chat_type field to ChannelMessage for DM vs group detection`
6. Description: Copy from `CHAT_TYPE_FEATURE_REQUEST.md`
7. Click "Create pull request"

## 6. Keep Fork Updated

To pull upstream changes:

```bash
# Fetch from upstream
git fetch origin

# Merge into your feature branch
git checkout feat/chat-type-detection
git merge origin/master

# Push updates to your fork
git push fork feat/chat-type-detection
```

## Current Commit

Latest commit on your local `master` branch:
```
commit 3555096
Author: Pinch Siener <pinch.siener@gmail.com>
Date:   Fri Mar 13 17:19:22 2026 -0400

    feat: add chat_type field to ChannelMessage for DM vs group detection
    
    - Add chat_type: Option<String> to ChannelMessage struct
    - Implement detection in WhatsApp Web adapter (@g.us = group, @c.us/@lid = dm)
    - Add chat_type to runtime trace logging
    - Set chat_type: None in other channels (backward compatible)
    
    This enables agents to distinguish between direct messages and group chats
    for context-aware behavior and security policies.
    
    Related: zeroclaw-labs/zeroclaw#2460
```

## Notes

- Your changes are committed locally
- Fork needs to be created via GitHub web UI (token lacks permissions)
- Once fork exists, you can push and maintain it from CLI
- This keeps your patch available for reinstall after `brew upgrade zeroclaw`
