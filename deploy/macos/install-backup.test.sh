#!/usr/bin/env bash
# shellcheck disable=SC2016
#   bash deploy/macos/install-backup.test.sh
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
tmp="$(mktemp -d)"
export HOME="$tmp/home"
mkdir -p "$HOME/.config/markhor" "$tmp/bin" "$tmp/repo/deploy" "$tmp/repo/target/release" "$tmp/repo/apps/web/dist"
touch "$tmp/repo/apps/web/dist/index.html" "$tmp/repo/target/release/markhor"
chmod +x "$tmp/repo/target/release/markhor"
cp -R "$root/deploy/macos" "$tmp/repo/deploy/macos"
printf '#!/bin/sh\necho Darwin\n' > "$tmp/bin/uname"
chmod +x "$tmp/bin/uname"
export PATH="$tmp/bin:$PATH"
failures=0

check() {
  if ! eval "$2"; then
    echo "FAIL: $1"
    failures=$((failures + 1))
  fi
}

(cd "$tmp/repo" && bash deploy/macos/install.sh --dry-run) > "$tmp/out" 2>&1
check "a backup agent plist is written" "grep -q 'would write $HOME/Library/LaunchAgents/local.markhor.backup.plist' $tmp/out"
check "the backup runs daily" "grep -q '<key>StartCalendarInterval</key>' $tmp/out"
check "the backup agent is loaded" "grep -q 'launchctl bootstrap .*local.markhor.backup.plist' $tmp/out"
check "the staged binary is flushed before the rename" "grep -q 'markhor.new sync-path .*markhor.new' $tmp/out"
check "the bin folder is flushed after the rename" "grep -q 'bin/markhor sync-path ' $tmp/out"

(cd "$tmp/repo" && bash deploy/macos/install.sh --dry-run --uninstall) > "$tmp/out" 2>&1
check "uninstall removes the backup agent" "grep -q 'rm -f $HOME/Library/LaunchAgents/local.markhor.backup.plist' $tmp/out"

[[ "$failures" -eq 0 ]] || { echo "$failures check(s) failed"; exit 1; }
echo "macos backup checks passed"
