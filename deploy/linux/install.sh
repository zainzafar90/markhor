#!/usr/bin/env bash
# Installs or upgrades Markhor as a systemd user service on Linux.
# Run from the repo root after building:
#   cargo build --release -p markhor-server
#   (cd apps/web && pnpm install --frozen-lockfile && pnpm build)
#   deploy/linux/install.sh [--bind ADDR:PORT] [--harness NAME]... [--peer-origin ORIGIN]...
#                           [--tailscale-https]
set -euo pipefail

port=7420
bind=""
harnesses=()
peers=()
tailscale_https=false

while [[ $# -gt 0 ]]; do
  case "$1" in
    --bind) bind="$2"; shift 2 ;;
    --harness) harnesses+=("$2"); shift 2 ;;
    --peer-origin) peers+=("$2"); shift 2 ;;
    --tailscale-https) tailscale_https=true; shift ;;
    *) echo "unknown option: $1" >&2; exit 2 ;;
  esac
done

fail() { echo "install: $*" >&2; exit 1; }

[[ "$(uname -s)" == "Linux" ]] || fail "this installer is for Linux"
command -v systemctl >/dev/null || fail "systemd is required"
! systemctl --user is-active --quiet zenro.service ||
  fail "zenro.service is still running; stop it first (docs/rename-markhor.md, step 5)"
[[ -x target/release/markhor ]] || fail "missing target/release/markhor; build it first"
[[ -f apps/web/dist/index.html ]] || fail "missing apps/web/dist; build the web UI first"

if [[ "$tailscale_https" == true ]]; then
  command -v tailscale >/dev/null || fail "--tailscale-https needs tailscale"
  command -v jq >/dev/null || fail "--tailscale-https needs jq (sudo apt install jq)"
  tailscale serve status >/dev/null 2>&1 ||
    fail "tailscale serve is not allowed for $USER; run once: sudo tailscale set --operator=$USER, then rerun (nothing was changed)"
fi

# shellcheck source=deploy/linux/install-env.sh
. "$(dirname "$0")/install-env.sh"

[[ -z "$bind" || "$bind" =~ ^([0-9.]+|\[[0-9a-f:.]+\]):[0-9]{1,5}$ ]] || fail "--bind $bind must be IP:PORT"

for harness in ${harnesses[@]+"${harnesses[@]}"}; do
  [[ "$harness" =~ ^[a-z]+$ ]] || fail "bad --harness: $harness"
done

for peer in ${peers[@]+"${peers[@]}"}; do
  [[ "$peer" =~ ^https?://([a-z0-9.-]+|\[[0-9a-f:.]+\])(:[0-9]{1,5})?$ ]] ||
    fail "--peer-origin $peer must be http(s)://host[:port], lowercase, no path"
done

harness_args="$(join_flag --harness ${harnesses[@]+"${harnesses[@]}"})"
peer_args="$(join_flag --peer-origin ${peers[@]+"${peers[@]}"})"

bin_dir="$HOME/.local/bin"
share_dir="$HOME/.local/share/markhor"
config_dir="$HOME/.config/markhor"
unit_dir="$HOME/.config/systemd/user"
data_dir="$HOME/.markhor"
[[ -d "$data_dir" || ! -d "$HOME/.zenro" ]] || data_dir="$HOME/.zenro"
legacy_env="$HOME/.config/zenro/zenro.env"

env_file="$config_dir/markhor.env"
pinned="$(setting "$(cat "$env_file" 2>/dev/null || true)" MARKHOR_DATA_DIR)"
[[ -z "$pinned" ]] || data_dir="$pinned"

install -d -m 700 "$data_dir" "$config_dir"
install -d "$bin_dir" "$share_dir" "$unit_dir"
install -m 755 target/release/markhor "$bin_dir/markhor.new"
mv "$bin_dir/markhor.new" "$bin_dir/markhor"
install -m 755 deploy/linux/markhor-offsite.sh "$bin_dir/markhor-offsite"

rm -rf "$share_dir/web.new"
cp -R apps/web/dist "$share_dir/web.new"
rm -rf "$share_dir/web.old"
[[ -d "$share_dir/web" ]] && mv "$share_dir/web" "$share_dir/web.old"
mv "$share_dir/web.new" "$share_dir/web"
rm -rf "$share_dir/web.old"

env_source="$env_file"
[[ -f "$env_file" || ! -f "$legacy_env" ]] || env_source="$legacy_env"

if [[ -f "$env_source" ]]; then
  settings="$(sed 's/^ZENRO_/MARKHOR_/' "$env_source")"
  echo "kept existing $env_source (flags you pass replace their line)"
  [[ -z "$bind" ]] || settings="$(set_line "$settings" MARKHOR_BIND "$bind")"
  [[ -z "$harness_args" ]] || settings="$(set_line "$settings" MARKHOR_HARNESS_ARGS "$harness_args")"
  [[ -z "$peer_args" ]] || settings="$(set_line "$settings" MARKHOR_PEER_ARGS "$peer_args")"
else
  echo "new $env_file (edit it to change the bind address, agents or peers)"

  if [[ -z "$bind" && "$tailscale_https" == true ]]; then
    bind="127.0.0.1:$port"
  elif [[ -z "$bind" ]]; then
    tailnet_ip="$(tailscale ip -4 2>/dev/null | head -n1 || true)"
    bind="${tailnet_ip:-127.0.0.1}:$port"
  fi

  # agent CLIs must be on the service's PATH
  settings="MARKHOR_BIND=$bind
MARKHOR_HARNESS_ARGS=${harness_args:---harness claude}
MARKHOR_PEER_ARGS=$peer_args
PATH=$PATH"
fi

settings="$(set_line "$settings" MARKHOR_DATA_DIR "$data_dir")"

(umask 077 && printf '%s\n' "$settings" > "$env_file.new")
mv "$env_file.new" "$env_file"

install -m 644 deploy/linux/markhor.service deploy/linux/markhor-backup.service \
  deploy/linux/markhor-backup.timer "$unit_dir/"

systemctl --user daemon-reload
systemctl --user enable markhor.service markhor-backup.timer >/dev/null
systemctl --user restart markhor.service
systemctl --user start markhor-backup.timer

if ! loginctl show-user "$USER" --property=Linger 2>/dev/null | grep -q yes; then
  loginctl enable-linger "$USER" 2>/dev/null ||
    echo "run once so Markhor keeps running after you log out: sudo loginctl enable-linger $USER"
fi

configured_bind="$(setting "$settings" MARKHOR_BIND)"

for _ in $(seq 1 50); do
  [[ -f "$data_dir/token" ]] && break
  sleep 0.2
done

[[ -f "$data_dir/token" ]] ||
  fail "Markhor did not start; see: journalctl --user -u markhor -n 50"

if [[ "$tailscale_https" == true ]]; then
  tailscale serve --bg --https=443 "http://$configured_bind" >/dev/null ||
    fail "tailscale serve failed; run once: sudo tailscale set --operator=$USER, then rerun"

  dns_name="$(tailscale status --json | jq -r '.Self.DNSName' | sed 's/\.$//')"
  [[ -n "$dns_name" && "$dns_name" != "null" ]] ||
    fail "no MagicDNS name; turn on MagicDNS and HTTPS in the Tailscale admin console"

  echo "Markhor is running. Open this on your devices:"
  echo "https://$dns_name/#token=$(cat "$data_dir/token")"
  exit 0
fi

echo "Markhor is running. Open this on your devices:"
"$bin_dir/markhor" pair --data-dir "$data_dir" --host "$configured_bind"
