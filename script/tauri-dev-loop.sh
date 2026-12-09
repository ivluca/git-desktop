#!/usr/bin/env bash
# Rebuild renderer + Rust, run the app briefly and print forwarded JS/IPC errors.
set -e
cd "$(dirname "$0")/.."
source ~/.cargo/env
# The bundle embeds the git SHA; repos with an unborn HEAD have none.
export CIRCLE_SHA1="${CIRCLE_SHA1:-$(git rev-parse HEAD 2>/dev/null || echo 0000000000000000000000000000000000000000)}"
TAURI_DEBUG_BUNDLE=1 node vendor/yarn-1.21.1.js -s compile:tauri 2>&1 | grep -E "^ERROR|^webpack|Can't" || true
(cd src-tauri && touch build.rs && cargo build 2>&1 | grep -E "^error|Finished")
pkill -f target/debug/github-desktop-lite 2>/dev/null || true
(cd src-tauri && GHD_SELFTEST="${GHD_SELFTEST:-}" GHD_SELFTEST_PUSH="${GHD_SELFTEST_PUSH:-}" GHD_SELFTEST_DIALOG="${GHD_SELFTEST_DIALOG:-}" timeout "${1:-20}" ./target/debug/github-desktop-lite > /tmp/lite.log 2>&1 &)
sleep "${2:-12}"
grep -E "^\[(js|ipc)" -A8 /tmp/lite.log | head -60
ps -eo rss,args | grep -E "[g]ithub-desktop-lite|[W]ebKit(Web|Network)" | awk '{s+=$1} END {printf "RSS TOTAL %.0f MB\n", s/1024}'
