#!/usr/bin/env bash
# Env-file helpers for install.sh (sourced).
#   join_flag FLAG VALUE...   -> "FLAG VALUE FLAG VALUE"
#   set_line TEXT KEY VALUE   -> TEXT with the KEY line replaced
#   setting TEXT KEY          -> value of KEY in TEXT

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

setting() { printf '%s\n' "$1" | sed -n "s/^$2=//p" | tail -n1; }
