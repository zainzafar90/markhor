#!/usr/bin/env bash
# Encrypts the newest Markhor backup with age and uploads it to Cloudflare R2
# (or any S3 endpoint). The box holds only the public key, so a compromised
# box cannot read old backups. Retention and delete-protection are bucket
# rules, so this never deletes anything.
set -euo pipefail

if [[ -z "${MARKHOR_DATA_DIR:-}" ]]; then
  MARKHOR_DATA_DIR="$(sed -n 's/^MARKHOR_DATA_DIR=//p' "$HOME/.config/markhor/markhor.env" 2>/dev/null | tail -n1 || true)"
fi
data_dir="${MARKHOR_DATA_DIR:-$HOME/.markhor}"
[[ -n "$MARKHOR_DATA_DIR" || ! -d "$HOME/.zenro" ]] || data_dir="$HOME/.zenro"
config="${MARKHOR_OFFSITE_CONFIG:-${ZENRO_OFFSITE_CONFIG:-}}"
if [[ -z "$config" ]]; then
  config="$HOME/.config/markhor/offsite.env"
  [[ -f "$config" || ! -f "$HOME/.config/zenro/offsite.env" ]] || config="$HOME/.config/zenro/offsite.env"
fi
backups="${MARKHOR_BACKUP_DIR:-${ZENRO_BACKUP_DIR:-$data_dir/backups}}"

if [[ ! -f "$config" ]]; then
  echo "markhor-offsite: not configured ($config missing); skipping"
  exit 0
fi

fail() { echo "markhor-offsite: $*" >&2; exit 1; }

[[ "$(stat -c %a "$config" 2>/dev/null || stat -f %Lp "$config")" == "600" ]] ||
  fail "$config must be mode 600"

# shellcheck source=/dev/null
source "$config"

for name in R2_ACCOUNT_ID R2_BUCKET R2_ACCESS_KEY_ID R2_SECRET_ACCESS_KEY AGE_RECIPIENT; do
  [[ -n "${!name:-}" ]] || fail "$name is not set in $config"
done

[[ "$AGE_RECIPIENT" == age1* ]] || fail "AGE_RECIPIENT must be an age public key (age1...)"
command -v age >/dev/null || fail "age is not installed (sudo apt install age)"

endpoint="${R2_ENDPOINT:-https://$R2_ACCOUNT_ID.r2.cloudflarestorage.com}"
region="${R2_REGION:-auto}"
# newest by the timestamp in the name, whichever prefix it carries
latest="$(find "$backups" -maxdepth 1 \( -name 'markhor-*.db' -o -name 'zenro-*.db' \) -type f |
  while IFS= read -r file; do
    name="$(basename "$file")"
    printf '%s %s\n' "${name#*-}" "$file"
  done | sort | tail -n1 | cut -d' ' -f2-)"

[[ -n "$latest" ]] || fail "no backups in $backups"

sealed="$(mktemp)"
trap 'rm -f "$sealed"' EXIT

gzip -c "$latest" | age -r "$AGE_RECIPIENT" > "$sealed"

key="zenro/$(hostname -s)/$(basename "$latest").gz.age"
sha="$(sha256sum "$sealed" | cut -d' ' -f1)"

curl -sS --fail-with-body --max-time 300 --retry 3 --retry-all-errors \
  --aws-sigv4 "aws:amz:$region:s3" \
  --user "$R2_ACCESS_KEY_ID:$R2_SECRET_ACCESS_KEY" \
  -H "x-amz-content-sha256: $sha" \
  -T "$sealed" "$endpoint/$R2_BUCKET/$key" >/dev/null

echo "markhor-offsite: uploaded $key ($(wc -c < "$sealed") bytes, encrypted)"
