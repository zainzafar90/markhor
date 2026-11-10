#!/usr/bin/env bash
#   deploy/release/update-sign.sh PRIVATE_KEY_FILE CHECKSUM_FILE...
# writes CHECKSUM_FILE.sig next to each checksum file
set -euo pipefail

fail() { echo "update-sign: $*" >&2; exit 1; }

[[ $# -ge 2 ]] || fail "usage: deploy/release/update-sign.sh PRIVATE_KEY_FILE CHECKSUM_FILE..."
key="$1"
shift
[[ -f "$key" && -r "$key" ]] || fail "cannot read the private key file $key"
command -v openssl >/dev/null || fail "needs openssl"

for sums in "$@"; do
  [[ -f "$sums" ]] || fail "no checksum file $sums"
  signature="$(openssl dgst -sha256 -sign "$key" "$sums" | openssl base64 -A)"
  [[ -n "$signature" ]] || fail "could not sign $sums"
  printf '%s\n' "$signature" > "$sums.sig"
  echo "signed $sums"
done
