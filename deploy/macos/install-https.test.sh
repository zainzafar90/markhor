#!/usr/bin/env bash
# shellcheck disable=SC2016
# Dry-runs deploy/macos/install.sh --tailscale-https against a stub tailscale.
#   bash deploy/macos/install-https.test.sh
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
failures=0

check() {
  if ! eval "$2"; then
    echo "FAIL: $1"
    failures=$((failures + 1))
  fi
}

new_sandbox() {
  tmp="$(mktemp -d)"
  export HOME="$tmp/home"
  mkdir -p "$HOME/.config/markhor" "$tmp/bin" "$tmp/repo/deploy" "$tmp/repo/target/release" "$tmp/repo/apps/web/dist"
  touch "$tmp/repo/apps/web/dist/index.html" "$tmp/repo/target/release/markhor"
  chmod +x "$tmp/repo/target/release/markhor"
  cp -R "$root/deploy/macos" "$tmp/repo/deploy/macos"
  stub uname 'echo Darwin'
  stub tailscale 'case "$1 $2" in
  "ip -4") echo 100.64.0.9 ;;
  "serve status") exit "${TS_STATUS_EXIT:-0}" ;;
esac'
  export PATH="$tmp/bin:$PATH"
}

stub() { printf '#!/bin/sh\n%s\n' "$2" > "$tmp/bin/$1"; chmod +x "$tmp/bin/$1"; }

dry_run() { (cd "$tmp/repo" && bash deploy/macos/install.sh --dry-run "$@") > "$tmp/out" 2>&1; }

command -v jq >/dev/null || { echo "skip: jq is needed"; exit 0; }
original_path="$PATH"

new_sandbox
printf 'MARKHOR_BIND=100.64.0.1:7420\nMARKHOR_HARNESS_ARGS=--harness claude\nMARKHOR_PEER_ARGS=\n' > "$HOME/.config/markhor/markhor.env"
dry_run --tailscale-https
check "https keeps the existing bind" "grep -qx 'MARKHOR_BIND=100.64.0.1:7420' $tmp/out"
check "https does not force loopback" "! grep -q '127.0.0.1' $tmp/out"
PATH="$original_path"

new_sandbox
dry_run --tailscale-https
check "fresh https defaults to loopback" "grep -qx 'MARKHOR_BIND=127.0.0.1:7420' $tmp/out"
PATH="$original_path"

new_sandbox
TS_STATUS_EXIT=1 dry_run --tailscale-https || true
check "blocked serve is reported" "grep -q 'nothing was changed' $tmp/out"
check "blocked serve changes nothing" "! grep -q 'would write\|^+' $tmp/out"
PATH="$original_path"

new_sandbox
mkdir -p "$HOME/.config/zenro" "$HOME/.zenro"
printf 'ZENRO_BIND=100.64.0.3:7420\nZENRO_HARNESS_ARGS=--harness codex\nZENRO_PEER_ARGS=\n' > "$HOME/.config/zenro/zenro.env"
dry_run
check "an old zenro.env seeds the new settings" "grep -qx 'MARKHOR_BIND=100.64.0.3:7420' $tmp/out"
check "an existing ~/.zenro is kept as the data folder" "grep -q '<string>$HOME/.zenro</string>' $tmp/out"
check "the old env file is left alone" "grep -qx 'ZENRO_BIND=100.64.0.3:7420' $HOME/.config/zenro/zenro.env"
PATH="$original_path"

new_sandbox
mkdir -p "$HOME/.zenro" "$HOME/.markhor"
dry_run && status=0 || status=$?
check "two data folders and no pin refuse" "[ $status -ne 0 ] && grep -q 'both ~/.markhor and ~/.zenro exist' $tmp/out"
PATH="$original_path"

new_sandbox
printf 'MARKHOR_DATA_DIR=%s\n' "$HOME/.gone" > "$HOME/.config/markhor/markhor.env"
dry_run && status=0 || status=$?
check "a pin to a missing folder refuses" "[ $status -ne 0 ] && grep -q 'does not exist' $tmp/out"
PATH="$original_path"

new_sandbox
printf 'MARKHOR_BIND=100.64.0.1:7420\nMARKHOR_HARNESS_ARGS=--harness claude\nMARKHOR_PEER_ARGS=\nMARKHOR_CLAUDE_BIN=/opt/claude\nZENRO_CODEX_BIN=/opt/codex\nMARKHOR_PI_BIN=/opt/pi\nMARKHOR_OPENCODE_BIN=/opt/oc\nPATH=/x\n' > "$HOME/.config/markhor/markhor.env"
dry_run
for pair in MARKHOR_CLAUDE_BIN:/opt/claude MARKHOR_CODEX_BIN:/opt/codex MARKHOR_PI_BIN:/opt/pi MARKHOR_OPENCODE_BIN:/opt/oc; do
  check "${pair%%:*} reaches the launchd environment" "grep -q '<key>${pair%%:*}</key><string>${pair#*:}</string>' $tmp/out"
done
check "arguments carried settings stay out of the environment" "! grep -q '<key>MARKHOR_\(BIND\|DATA_DIR\|HARNESS_ARGS\|PEER_ARGS\)</key>' $tmp/out"
PATH="$original_path"

new_sandbox
mkdir -p "$HOME/Library/LaunchAgents"
touch "$HOME/Library/LaunchAgents/local.zenro.plist"
dry_run --bind 127.0.0.1:7420 && status=0 || status=$?
check "an enabled local.zenro.plist refuses" "[ $status -ne 0 ] && grep -q 'local.zenro.plist is still enabled' $tmp/out"
PATH="$original_path"

if [[ "$failures" -gt 0 ]]; then
  echo "$failures check(s) failed"
  exit 1
fi

echo "macos installer checks passed"
