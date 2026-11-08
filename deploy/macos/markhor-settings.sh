#!/usr/bin/env bash
# shellcheck disable=SC2154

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

check_settings() {
  [[ "$bind" =~ ^([0-9.]+|\[[0-9a-f:.]+\]):[0-9]{1,5}$ ]] || fail "MARKHOR_BIND=$bind must be IP:PORT"

  for word in ${harness_words[@]+"${harness_words[@]}"}; do
    [[ "$word" == --harness || "$word" =~ ^[a-z]+$ ]] || fail "bad harness: $word"
  done

  for word in ${peer_words[@]+"${peer_words[@]}"}; do
    [[ "$word" == --peer-origin || "$word" =~ ^https?://([a-z0-9.-]+|\[[0-9a-f:.]+\])(:[0-9]{1,5})?$ ]] ||
      fail "peer origin $word must be http(s)://host[:port], lowercase, no path"
  done
}
