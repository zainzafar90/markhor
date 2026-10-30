#!/usr/bin/env bash
# Env-file helpers for install.sh (sourced).
#   join_flag FLAG VALUE...   -> "FLAG VALUE FLAG VALUE"
#   set_line TEXT KEY VALUE   -> TEXT with the KEY line replaced
#   setting TEXT KEY          -> value of KEY in TEXT
#   choose_data_dir PIN       -> sets data_dir; fails on a missing pin or two folders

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

choose_data_dir() {
  if [[ -n "$1" ]]; then
    [[ -d "$1" ]] || fail "MARKHOR_DATA_DIR=$1 does not exist; fix the pin in $env_file (docs/rename-markhor.md)"
    data_dir="$1"
  elif [[ -d "$HOME/.markhor" && -d "$HOME/.zenro" ]]; then
    fail "both ~/.markhor and ~/.zenro exist; set MARKHOR_DATA_DIR in $env_file to the one you use"
  elif [[ -d "$HOME/.zenro" && ! -d "$HOME/.markhor" ]]; then
    data_dir="$HOME/.zenro"
  else
    data_dir="$HOME/.markhor"
  fi
}
