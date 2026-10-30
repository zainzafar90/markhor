#!/usr/bin/env bash
# shellcheck disable=SC2016
# Runs deploy/linux/install.sh against stub systemctl/tailscale in a temp HOME.
#   bash deploy/linux/install-env.test.sh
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
  mkdir -p "$HOME/.markhor" "$HOME/.config/markhor" "$tmp/bin" "$tmp/repo/deploy" "$tmp/repo/target/release" "$tmp/repo/apps/web/dist"
  touch "$HOME/.markhor/token" "$tmp/repo/apps/web/dist/index.html"
  cp -R "$root/deploy/linux" "$tmp/repo/deploy/linux"
  printf '#!/bin/sh\necho "pair $*"\n' > "$tmp/repo/target/release/markhor"
  chmod +x "$tmp/repo/target/release/markhor"
  stub uname 'echo Linux'
  stub systemctl 'for unit; do :; done
case "$*" in
  *is-active*) [ "$unit" = markhor.service ] && exit "${NEW_INACTIVE:-0}"
    case " ${ACTIVE_UNITS:-} " in *" $unit "*) exit 0 ;; esac; exit 1 ;;
  *ActiveState*) case " ${ACTIVE_UNITS:-} " in *" $unit "*) echo active; exit 0 ;; esac
    case " ${ACTIVATING_UNITS:-} " in *" $unit "*) echo activating; exit 0 ;; esac; echo inactive; exit 0 ;;
  *is-enabled*) case " ${ENABLED_UNITS:-} " in *" $unit "*) echo enabled; exit 0 ;; esac
    case " ${STATIC_UNITS:-} " in *" $unit "*) echo static; exit 0 ;; esac; echo disabled; exit 1 ;;
esac
echo "systemctl $*" >> "$LOG"'
  stub curl 'echo "${CURL_CODE:-200}"'
  stub sleep 'exit 0'
  stub loginctl 'echo Linger=yes'
  stub tailscale 'echo "tailscale $*" >> "$LOG"
case "$1 $2" in
  "ip -4") echo 100.64.0.9 ;;
  "serve status") exit "${TS_STATUS_EXIT:-0}" ;;
  "status --json") echo "{\"Self\":{\"DNSName\":\"box.tn.ts.net.\"}}" ;;
esac'
  export LOG="$tmp/calls.log"
  : > "$LOG"
  export PATH="$tmp/bin:$PATH"
}

stub() { printf '#!/bin/sh\n%s\n' "$2" > "$tmp/bin/$1"; chmod +x "$tmp/bin/$1"; }

install_run() { (cd "$tmp/repo" && bash deploy/linux/install.sh "$@") > "$tmp/out" 2>&1; }

env_file() { echo "$HOME/.config/markhor/markhor.env"; }

seed_env() {
  printf 'MARKHOR_BIND=100.64.0.1:7420\nMARKHOR_HARNESS_ARGS=--harness claude\nMARKHOR_PEER_ARGS=\nPATH=/x\n' > "$(env_file)"
}

command -v jq >/dev/null || { echo "skip: jq is needed"; exit 0; }
original_path="$PATH"

new_sandbox; seed_env
install_run --bind 100.64.0.2:7421 --harness codex --harness opencode --peer-origin https://a.ts.net
check "bind replaces MARKHOR_BIND" "grep -qx 'MARKHOR_BIND=100.64.0.2:7421' $(env_file)"
check "harness replaces its line" "grep -qx 'MARKHOR_HARNESS_ARGS=--harness codex --harness opencode' $(env_file)"
check "peer replaces its line" "grep -qx 'MARKHOR_PEER_ARGS=--peer-origin https://a.ts.net' $(env_file)"
check "other lines kept" "grep -qx 'PATH=/x' $(env_file)"
check "one bind line only" "[ \"\$(grep -c '^MARKHOR_BIND=' $(env_file))\" = 1 ]"
PATH="$original_path"

new_sandbox; seed_env
install_run
check "no flags leave the env untouched" "grep -qx 'MARKHOR_BIND=100.64.0.1:7420' $(env_file)"
PATH="$original_path"

new_sandbox; seed_env
install_run --tailscale-https
check "https keeps the existing bind" "grep -qx 'MARKHOR_BIND=100.64.0.1:7420' $(env_file)"
check "serve points at the existing bind" "grep -q 'tailscale serve --bg --https=443 http://100.64.0.1:7420' $LOG"
PATH="$original_path"

new_sandbox
install_run --tailscale-https
check "fresh https defaults to loopback" "grep -qx 'MARKHOR_BIND=127.0.0.1:7420' $(env_file)"
PATH="$original_path"

new_sandbox; seed_env
TS_STATUS_EXIT=1 install_run --tailscale-https --bind 127.0.0.1:7420 && status=0 || status=$?
check "blocked serve fails the install" "[ $status -ne 0 ]"
check "blocked serve names the operator fix" "grep -q 'sudo tailscale set --operator=' $tmp/out"
check "blocked serve keeps the env" "grep -qx 'MARKHOR_BIND=100.64.0.1:7420' $(env_file)"
check "blocked serve installs no binary" "[ ! -e $HOME/.local/bin/markhor ]"
check "blocked serve never restarts the service" "! grep -q systemctl $LOG"
PATH="$original_path"

for unit in zenro.service zenro-backup.service zenro-backup.timer; do
  new_sandbox
  ACTIVE_UNITS="$unit" install_run && status=0 || status=$?
  check "a running $unit stops the install" "[ $status -ne 0 ] && grep -q '$unit is still running' $tmp/out"
  check "that refusal touches no unit" "! grep -q systemctl $LOG"
  PATH="$original_path"

  PATH="$original_path"
done

for unit in zenro.service zenro-backup.timer; do
  new_sandbox
  ENABLED_UNITS="$unit" install_run && status=0 || status=$?
  check "an enabled $unit stops the install" "[ $status -ne 0 ] && grep -q '$unit is still enabled' $tmp/out"
  check "that refusal installs nothing" "! grep -q systemctl $LOG && [ ! -e $HOME/.local/bin/markhor ]"
  PATH="$original_path"
done

new_sandbox
ACTIVATING_UNITS="zenro-backup.service" install_run && status=0 || status=$?
check "a backup still starting stops the install" "[ $status -ne 0 ] && grep -q 'zenro-backup.service is still running' $tmp/out"
PATH="$original_path"

new_sandbox
STATIC_UNITS="zenro-backup.service" install_run && status=0 || status=$?
check "the static old backup service does not block the install" "[ $status -eq 0 ]"
PATH="$original_path"

new_sandbox
CURL_CODE=000 install_run && status=0 || status=$?
check "a server that does not answer fails the install" "[ $status -ne 0 ] && grep -q 'Markhor did not start' $tmp/out && ! grep -q 'is running' $tmp/out"
PATH="$original_path"

new_sandbox
NEW_INACTIVE=3 install_run && status=0 || status=$?
check "an inactive service fails the install even if the port answers" "[ $status -ne 0 ] && grep -q 'Markhor did not start' $tmp/out"
PATH="$original_path"

new_sandbox
rm -rf "$HOME/.markhor"; mkdir -p "$HOME/.zenro" "$HOME/.config/zenro"
touch "$HOME/.zenro/token"
printf 'ZENRO_BIND=100.64.0.7:7420\nZENRO_HARNESS_ARGS=--harness codex\nZENRO_PEER_ARGS=\n' > "$HOME/.config/zenro/zenro.env"
install_run
check "an old zenro.env seeds the new env file" "grep -qx 'MARKHOR_BIND=100.64.0.7:7420' $(env_file)"
check "the old env file is left alone" "grep -qx 'ZENRO_BIND=100.64.0.7:7420' $HOME/.config/zenro/zenro.env"
check "an existing ~/.zenro stays the data folder" "[ ! -e $HOME/.markhor ] && grep -q -- '--data-dir $HOME/.zenro' $tmp/out"
PATH="$original_path"

new_sandbox
install_run
check "the data folder is pinned in the shared env file" "grep -qx 'MARKHOR_DATA_DIR=$HOME/.markhor' $(env_file)"
check "the service passes the pinned folder" "grep -q -- '--data-dir \${MARKHOR_DATA_DIR}' $HOME/.config/systemd/user/markhor.service"
check "the backup job reads the same env file" "grep -q 'EnvironmentFile=.*markhor.env' $HOME/.config/systemd/user/markhor-backup.service"
PATH="$original_path"

new_sandbox; seed_env
mkdir -p "$HOME/.zenro"; touch "$HOME/.zenro/token"
printf 'MARKHOR_DATA_DIR=%s\n' "$HOME/.zenro" >> "$(env_file)"
install_run
check "an existing pin survives a later ~/.markhor" "grep -qx 'MARKHOR_DATA_DIR=$HOME/.zenro' $(env_file)"
check "one pin line only" "[ \"\$(grep -c '^MARKHOR_DATA_DIR=' $(env_file))\" = 1 ]"
PATH="$original_path"

new_sandbox
mkdir -p "$HOME/.zenro"
install_run && status=0 || status=$?
check "two data folders and no pin refuse" "[ $status -ne 0 ] && grep -q 'both ~/.markhor and ~/.zenro exist' $tmp/out"
check "that refusal touches no unit" "! grep -q systemctl $LOG"
PATH="$original_path"

new_sandbox; seed_env
printf 'MARKHOR_DATA_DIR=%s\n' "$HOME/.gone" >> "$(env_file)"
install_run && status=0 || status=$?
check "a pin to a missing folder refuses" "[ $status -ne 0 ] && grep -q 'does not exist' $tmp/out && [ ! -e $HOME/.gone ]"
PATH="$original_path"

if [[ "$failures" -gt 0 ]]; then
  echo "$failures check(s) failed"
  exit 1
fi

echo "linux installer checks passed"
