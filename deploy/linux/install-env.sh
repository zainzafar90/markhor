#!/usr/bin/env bash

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
  if [[ -z "$1" ]]; then
    data_dir="$HOME/.markhor"
    return 0
  fi

  [[ -d "$1" ]] || fail "MARKHOR_DATA_DIR=$1 does not exist; fix the pin in $env_file"
  data_dir="$1"
}

wait_healthy() {
  local status=""
  for _ in $(seq 1 50); do
    status="$(curl -sg -o /dev/null -w '%{http_code}' --max-time 1 "http://$1/" || true)"
    [[ "$status" == 200 ]] && systemctl --user is-active --quiet markhor.service && return 0
    sleep 0.2
  done
  return 1
}
