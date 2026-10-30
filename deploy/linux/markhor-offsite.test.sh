#!/usr/bin/env bash
# shellcheck disable=SC2016
# Runs deploy/linux/markhor-offsite.sh against stub age/curl in a temp HOME.
#   bash deploy/linux/markhor-offsite.test.sh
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
  mkdir -p "$HOME/.markhor/backups" "$HOME/.config/markhor" "$HOME/.config/zenro" "$tmp/bin"
  printf '#!/bin/sh\ncat\n' > "$tmp/bin/age"
  printf '#!/bin/sh\nexit 0\n' > "$tmp/bin/curl"
  printf '#!/bin/sh\ncat >/dev/null\necho 0000 -\n' > "$tmp/bin/sha256sum"
  chmod +x "$tmp/bin/"*
  export PATH="$tmp/bin:$PATH"
}

config() {
  printf 'R2_ACCOUNT_ID=a\nR2_BUCKET=b\nR2_ACCESS_KEY_ID=k\nR2_SECRET_ACCESS_KEY=s\nAGE_RECIPIENT=age1x\n' > "$1"
  chmod 600 "$1"
}

run() { bash "$root/deploy/linux/markhor-offsite.sh" > "$tmp/out" 2>&1 || true; }
original_path="$PATH"

new_sandbox; config "$HOME/.config/markhor/offsite.env"
touch "$HOME/.markhor/backups/markhor-20260101T000000Z.db" "$HOME/.markhor/backups/zenro-20260301T000000Z.db"
run
check "an old zenro backup is selected when it is the newest" "grep -q 'zenro-20260301T000000Z.db' $tmp/out"
touch "$HOME/.markhor/backups/markhor-20260401T000000Z.db"
run
check "a newer markhor backup wins over a zenro one" "grep -q 'markhor-20260401T000000Z.db' $tmp/out"
PATH="$original_path"

new_sandbox; config "$HOME/.config/zenro/offsite.env"
touch "$HOME/.markhor/backups/markhor-20260101T000000Z.db"
MARKHOR_OFFSITE_CONFIG="$HOME/missing.env" run
check "an explicit config that is missing skips, never the old default" "grep -q 'not configured' $tmp/out"
run
check "with no override the old default config is used" "grep -q 'uploaded' $tmp/out"
PATH="$original_path"

new_sandbox; config "$HOME/.config/markhor/offsite.env"
mkdir -p "$HOME/elsewhere/backups"
touch "$HOME/elsewhere/backups/markhor-20260101T000000Z.db"
MARKHOR_DATA_DIR="$HOME/elsewhere" run
check "the pinned data folder is used" "grep -q 'uploaded' $tmp/out"
PATH="$original_path"

new_sandbox; config "$HOME/.config/markhor/offsite.env"
mkdir -p "$HOME/.zenro/backups"
touch "$HOME/.zenro/backups/markhor-20260101T000000Z.db"
run
check "with only ~/.zenro the default order picks it" "grep -q 'markhor-20260101T000000Z.db' $tmp/out"
mkdir -p "$HOME/pinned/backups"
touch "$HOME/pinned/backups/markhor-20260202T000000Z.db"
printf 'MARKHOR_DATA_DIR=%s\n' "$HOME/pinned" > "$HOME/.config/markhor/markhor.env"
run
check "the service env pin wins over the default order" "grep -q 'markhor-20260202T000000Z.db' $tmp/out"
PATH="$original_path"

if [[ "$failures" -gt 0 ]]; then
  echo "$failures check(s) failed"
  exit 1
fi

echo "offsite checks passed"
