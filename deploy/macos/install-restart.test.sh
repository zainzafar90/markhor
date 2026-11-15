#!/usr/bin/env bash
# shellcheck disable=SC2016
#   bash deploy/macos/install-restart.test.sh
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
tmp="$(mktemp -d)"
export HOME="$tmp/home"
mkdir -p "$HOME/.config/markhor" "$tmp/bin" "$tmp/repo/deploy" "$tmp/repo/target/release" "$tmp/repo/apps/web/dist/assets"
touch "$tmp/repo/apps/web/dist/index.html"
cp -R "$root/deploy/macos" "$tmp/repo/deploy/macos"
failures=0

stub() { printf '#!/bin/sh\n%s\n' "$2" > "$tmp/bin/$1"; chmod +x "$tmp/bin/$1"; }
check() { eval "$2" || { echo "FAIL: $1"; failures=$((failures + 1)); }; }

real_cp="$(command -v cp)"
stub uname 'echo Darwin'
stub curl 'echo 200'
stub launchctl 'echo "$@" >> "$LOG"'
stub sleep 'exit 0'
stub cp 'case "$*" in *-Rpn*) exit 1 ;; esac; exec '"$real_cp"' "$@"'
printf '#!/bin/sh\ncase "$1" in pair) echo pair-link ;; esac\n' > "$tmp/repo/target/release/markhor"
chmod +x "$tmp/repo/target/release/markhor"
export PATH="$tmp/bin:$PATH" LOG="$tmp/launchctl.log"

mkdir -p "$HOME/.local/share/markhor/web/assets" "$HOME/.markhor"
touch "$HOME/.local/share/markhor/web/assets/old.js" "$HOME/.markhor/token"
printf 'MARKHOR_BIND=127.0.0.1:7420\nMARKHOR_HARNESS_ARGS=--harness claude\nMARKHOR_PEER_ARGS=\n' > "$HOME/.config/markhor/markhor.env"

(cd "$tmp/repo" && bash deploy/macos/install.sh) > "$tmp/out" 2>&1 || true
check "a failed chunk copy still restarts the server" "grep -q '^bootstrap ' $LOG"
check "the install reports the server running" "grep -q 'Markhor is running' $tmp/out"

rm -rf "$tmp"
[[ "$failures" -eq 0 ]] || exit 1
echo "ok"
