#!/usr/bin/env bash
# Installs or upgrades Markhor as a launchd user agent on macOS.
# Run from the repo root after building (see docs/mac.md):
#   deploy/macos/install.sh [--bind ADDR:PORT] [--harness NAME]... [--peer-origin ORIGIN]...
#                           [--tailscale-https] [--dry-run] [--uninstall]
set -euo pipefail

port=7420
bind=""
harnesses=()
peers=()
tailscale_https=false
dry_run=false
uninstall=false

while [[ $# -gt 0 ]]; do
  case "$1" in
    --bind) bind="${2:?--bind needs ADDR:PORT}"; shift 2 ;;
    --harness) harnesses+=("${2:?--harness needs a name}"); shift 2 ;;
    --peer-origin) peers+=("${2:?--peer-origin needs an origin}"); shift 2 ;;
    --tailscale-https) tailscale_https=true; shift ;;
    --dry-run) dry_run=true; shift ;;
    --uninstall) uninstall=true; shift ;;
    *) echo "unknown option: $1" >&2; exit 2 ;;
  esac
done

fail() { echo "install: $*" >&2; exit 1; }

# shellcheck source=deploy/macos/markhor-plist.sh
. "$(dirname "$0")/markhor-plist.sh"

run() {
  if [[ "$dry_run" == true ]]; then
    printf '+'; printf ' %q' "$@"; printf '\n'
  else
    "$@"
  fi
}

label="local.markhor"
domain="gui/$(id -u)"
bin_dir="$HOME/.local/bin"
share_dir="$HOME/.local/share/markhor"
config_dir="$HOME/.config/markhor"
env_file="$config_dir/markhor.env"
legacy_env="$HOME/.config/zenro/zenro.env"
log_dir="$HOME/Library/Logs/markhor"
plist="$HOME/Library/LaunchAgents/$label.plist"

[[ "$(uname -s)" == "Darwin" ]] || fail "this installer is for macOS"

if [[ "$uninstall" == true ]]; then
  run launchctl bootout "$domain/$label" 2>/dev/null || true
  run rm -f "$plist"
  echo "Markhor is stopped and won't start at login. Kept your data folder and $env_file."
  exit 0
fi

# the pin is MARKHOR_DATA_DIR in the environment, else in the env file
pinned="${MARKHOR_DATA_DIR:-$(sed -n 's/^MARKHOR_DATA_DIR=//p' "$env_file" 2>/dev/null | tail -n1 || true)}"
data_dir="$HOME/.markhor"

if [[ -n "$pinned" ]]; then
  [[ -d "$pinned" ]] || fail "MARKHOR_DATA_DIR=$pinned does not exist; fix the pin (docs/rename-markhor.md)"
  data_dir="$pinned"
elif [[ -d "$HOME/.markhor" && -d "$HOME/.zenro" ]]; then
  fail "both ~/.markhor and ~/.zenro exist; set MARKHOR_DATA_DIR to the one you use"
elif [[ -d "$HOME/.zenro" ]]; then
  data_dir="$HOME/.zenro"
fi

if [[ "$dry_run" != true ]] && launchctl print "$domain/local.zenro" >/dev/null 2>&1; then
  fail "local.zenro is still loaded; stop it first (docs/rename-markhor.md, step 1)"
fi

[[ ! -e "$HOME/Library/LaunchAgents/local.zenro.plist" ]] ||
  fail "local.zenro.plist is still enabled; move it aside first (docs/rename-markhor.md, step 1)"

[[ -x target/release/markhor ]] || fail "missing target/release/markhor; build it first"
[[ -f apps/web/dist/index.html ]] || fail "missing apps/web/dist; build the web UI first"

ts_app="/Applications/Tailscale.app/Contents/MacOS/Tailscale"
ts="$(command -v tailscale || true)"
[[ -n "$ts" || ! -x "$ts_app" ]] || ts="$ts_app"

if [[ "$tailscale_https" == true ]]; then
  [[ -n "$ts" ]] || fail "--tailscale-https needs the Tailscale app or CLI"
  command -v jq >/dev/null || fail "--tailscale-https needs jq"
  "$ts" serve status >/dev/null 2>&1 ||
    fail "tailscale serve is unavailable; sign in to Tailscale and turn on HTTPS Certificates, then rerun (nothing was changed)"
fi

join_flag() {
  local flag="$1" out=""
  shift
  for value in "$@"; do out+="$flag $value "; done
  printf '%s' "${out% }"
}

set_line() {
  printf '%s\n' "$1" | grep -v "^$2=" || true
  printf '%s=%s\n' "$2" "$3"
}

setting() { printf '%s\n' "$settings" | sed -n "s/^$1=//p" | tail -n1; }

harness_args="$(join_flag --harness ${harnesses[@]+"${harnesses[@]}"})"
peer_args="$(join_flag --peer-origin ${peers[@]+"${peers[@]}"})"

env_source="$env_file"
[[ -f "$env_file" || ! -f "$legacy_env" ]] || env_source="$legacy_env"

if [[ -f "$env_source" ]]; then
  settings="$(sed 's/^ZENRO_/MARKHOR_/' "$env_source")"
  echo "kept existing $env_source (flags you pass replace their line)"
  [[ -z "$bind" ]] || settings="$(set_line "$settings" MARKHOR_BIND "$bind")"
  [[ -z "$harness_args" ]] || settings="$(set_line "$settings" MARKHOR_HARNESS_ARGS "$harness_args")"
  [[ -z "$peer_args" ]] || settings="$(set_line "$settings" MARKHOR_PEER_ARGS "$peer_args")"
else
  if [[ -z "$bind" && "$tailscale_https" == true ]]; then
    bind="127.0.0.1:$port"
  fi

  if [[ -z "$bind" && -n "$ts" ]]; then
    tailnet_ip="$("$ts" ip -4 2>/dev/null | head -n1 || true)"
    [[ -z "$tailnet_ip" ]] || bind="$tailnet_ip:$port"
  fi
  [[ -n "$bind" ]] || fail "no Tailscale address found; pass --bind <tailscale-ip>:$port"
  # agent CLIs must be on the agent's PATH
  settings="MARKHOR_BIND=$bind
MARKHOR_HARNESS_ARGS=${harness_args:---harness claude}
MARKHOR_PEER_ARGS=$peer_args
PATH=$PATH"
  echo "new $env_file (edit it to change the bind address, agents or peers)"
fi

settings="$(set_line "$settings" MARKHOR_DATA_DIR "$data_dir")"
bind="$(setting MARKHOR_BIND)"
read -r -a harness_words <<< "$(setting MARKHOR_HARNESS_ARGS)"
read -r -a peer_words <<< "$(setting MARKHOR_PEER_ARGS)"

[[ "$bind" =~ ^([0-9.]+|\[[0-9a-f:.]+\]):[0-9]{1,5}$ ]] || fail "MARKHOR_BIND=$bind must be IP:PORT"

for word in ${harness_words[@]+"${harness_words[@]}"}; do
  [[ "$word" == --harness || "$word" =~ ^[a-z]+$ ]] || fail "bad harness: $word"
done

for word in ${peer_words[@]+"${peer_words[@]}"}; do
  [[ "$word" == --peer-origin || "$word" =~ ^https?://([a-z0-9.-]+|\[[0-9a-f:.]+\])(:[0-9]{1,5})?$ ]] ||
    fail "peer origin $word must be http(s)://host[:port], lowercase, no path"
done

args=("$bin_dir/markhor" serve --data-dir "$data_dir" --web-dir "$share_dir/web" --bind "$bind"
  ${harness_words[@]+"${harness_words[@]}"} ${peer_words[@]+"${peer_words[@]}"})

write_file() {
  if [[ "$dry_run" == true ]]; then
    echo "--- would write $1 (mode $2):"
    printf '%s\n' "$3"
    return
  fi
  (umask 077 && printf '%s\n' "$3" > "$1.new")
  chmod "$2" "$1.new"
  mv "$1.new" "$1"
}

run install -d -m 700 "$data_dir" "$config_dir"
run install -d "$bin_dir" "$share_dir" "$log_dir" "$(dirname "$plist")"
run install -m 755 target/release/markhor "$bin_dir/markhor.new"
run mv "$bin_dir/markhor.new" "$bin_dir/markhor"
run rm -rf "$share_dir/web.new" "$share_dir/web.old"
run cp -R apps/web/dist "$share_dir/web.new"
[[ ! -d "$share_dir/web" ]] || run mv "$share_dir/web" "$share_dir/web.old"
run mv "$share_dir/web.new" "$share_dir/web"
run rm -rf "$share_dir/web.old"

write_file "$env_file" 600 "$settings"
run launchctl bootout "$domain/$label" 2>/dev/null || true
write_file "$plist" 644 "$(render_plist "$label" "$log_dir/markhor.log" "$settings" "${args[@]}")"

# bootstrap fails while the old agent exits
for attempt in 1 2 3 4 5 6 7 8 9 10; do
  run launchctl bootstrap "$domain" "$plist" 2>/dev/null && break
  [[ "$attempt" -lt 10 ]] || fail "launchctl bootstrap failed; run: launchctl bootstrap $domain $plist"
  sleep 0.5
done

if [[ "$dry_run" == true ]]; then
  echo "dry run: nothing was installed; the pairing link prints on a real run"
  exit 0
fi

status=""
for _ in $(seq 1 50); do
  status="$(curl -sg -o /dev/null -w '%{http_code}' --max-time 1 "http://$bind/" || true)"
  [[ "$status" != 200 ]] || break
  sleep 0.2
done
[[ "$status" == 200 && -f "$data_dir/token" ]] || fail "Markhor did not start; see $log_dir/markhor.log"

if [[ "$tailscale_https" == true ]]; then
  "$ts" serve --bg --https=443 "http://$bind" >/dev/null ||
    fail "tailscale serve failed; check that Tailscale is signed in and HTTPS is on"

  dns_name="$("$ts" status --json | jq -r '.Self.DNSName' | sed 's/\.$//')"
  [[ -n "$dns_name" && "$dns_name" != "null" ]] ||
    fail "no MagicDNS name; turn on MagicDNS and HTTPS in the Tailscale admin console"

  echo "Markhor is running. Open this on your devices:"
  echo "https://$dns_name/#token=$(cat "$data_dir/token")"
  exit 0
fi

echo "Markhor is running. Open this on your devices:"
"$bin_dir/markhor" pair --data-dir "$data_dir" --host "$bind"
