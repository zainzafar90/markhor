#!/usr/bin/env bash
#   deploy/release/update-key-create.sh PRIVATE_KEY_FILE
# writes the private key (mode 600), prints only the public key
set -euo pipefail

fail() { echo "update-key-create: $*" >&2; exit 1; }

[[ $# -eq 1 && -n "$1" ]] || fail "usage: deploy/release/update-key-create.sh PRIVATE_KEY_FILE"
key="$1"
[[ ! -e "$key" ]] || fail "$key already exists; it is never overwritten"
command -v openssl >/dev/null || fail "needs openssl"

umask 077
openssl ecparam -name prime256v1 -genkey -noout -out "$key"
chmod 600 "$key"

public="$(openssl pkey -in "$key" -pubout -outform DER | openssl base64 -A)"
printf '%s\n' "$public"
