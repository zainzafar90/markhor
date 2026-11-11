#!/bin/sh
# Fake Claude CLI. Never the real one.
# FAKE_CLAUDE_LOG_DIR: where args, cwd, stdin and pids go.
# FAKE_CLAUDE_FRAMES: jsonl to replay; {{session}} becomes the id.
# FAKE_CLAUDE_MODE: replay | silent | hang | interrupt | stubborn | deaf
#   | approve (finish after one decision) | approve-wait (finish on interrupt)
#   | warm (replay per stdin message until EOF)
#   | warm-wake (warm, plus FAKE_CLAUDE_WAKE after turn one; its part
#     after a SPLIT line comes a second later).
# FAKE_CLAUDE_INIT_ONCE: later warm turns replay without init.
# FAKE_CLAUDE_LIFECYCLE: report command_lifecycle per prompt uuid.
# FAKE_CLAUDE_REFUSE: settings requests get an error reply.
# FAKE_CLAUDE_MODE=steer: frames up to SPLIT, then read
#   FAKE_CLAUDE_STEERS steers (default 1) and FAKE_CLAUDE_STEER:
#   take | abort (aborted result first) | late (result before start)
#   | cancel (result, then cancelled) | quiet (result, no lifecycle).
# FAKE_CLAUDE_LOST: stderr | result; --resume says "No conversation found".
# Modes linger (replay, then stay alive) and stderr-exit (bad stderr, exit 1).
# Frames lines "#sleep N" pause the replay.
# Tests set them in ./fake-claude.env (the turn cwd).

[ "${1:-}" = --version ] && { echo "2.1.319 (Claude Code)"; exit 0; }
[ -f ./fake-claude.env ] && . ./fake-claude.env
log="${FAKE_CLAUDE_LOG_DIR:?}"
. "$(dirname "$0")/../../../server/tests/support/fake-agent-lifetime.sh"

printf '%s\n' "$@" > "$log/args"
pwd > "$log/cwd"
echo $$ > "$log/pid"
echo $$ >> "$log/spawns"

if [ -n "${FAKE_CLAUDE_HOOK:-}" ]; then
  case "$*" in
    *'"disableAllHooks":true'*) ;;
    *) printf 'ran\n' >> "$log/startup-hook" ;;
  esac
fi

session=""
flag=""
while [ "$#" -gt 0 ]; do
  case "$1" in
    --session-id|--resume) flag="$1"; shift; session="$1" ;;
  esac
  shift
done

if [ "$flag" = --resume ] && [ -n "${FAKE_CLAUDE_LOST:-}" ]; then
  lost="No conversation found with session ID: $session"
  echo "$lost" >&2
  [ "$FAKE_CLAUDE_LOST" = result ] && printf '{"type":"result","subtype":"error_during_execution","is_error":true,"errors":["%s"],"usage":{"input_tokens":0,"output_tokens":0}}\n' "$lost"
  exit 1
fi

[ "${FAKE_CLAUDE_MODE:-}" = deaf ] && exit 0

read -r prompt || exit 3
printf '%s\n' "$prompt" >> "$log/stdin"

if [ -n "${FAKE_CLAUDE_OWNER_DB:-}" ]; then
  python3 - "$FAKE_CLAUDE_OWNER_DB" "$$" "$log/owned-before-prompt" <<'PY'
import sqlite3
import sys
with sqlite3.connect(sys.argv[1]) as conn:
    owned = conn.execute("SELECT 1 FROM run_processes WHERE process_group = ?", (int(sys.argv[2]),)).fetchone()
with open(sys.argv[3], "w") as out:
    out.write("yes" if owned else "no")
PY
fi

replay() {
  LC_ALL=C sed "s/{{session}}/$session/g" "$FAKE_CLAUDE_FRAMES" | while IFS= read -r frame || [ -n "$frame" ]; do
    case "$frame" in
      '#sleep '*) sleep "${frame#'#sleep '}" ;;
      *) printf '%s\n' "$frame" ;;
    esac
  done
}
later() {
  if [ -n "${FAKE_CLAUDE_INIT_ONCE:-}" ]; then replay | grep -v '"subtype":"init"'; else replay; fi
}
uuid_of() { printf '%s' "$1" | sed -n 's/.*"uuid":"\([^"]*\)".*/\1/p'; }
request_of() { printf '%s' "$1" | sed -n 's/.*"request_id":"\([^"]*\)".*/\1/p'; }
lifecycle() {
  [ -n "${FAKE_CLAUDE_LIFECYCLE:-}" ] || return 0
  printf '{"type":"command_lifecycle","command_uuid":"%s","state":"%s"}\n' "$1" "$2"
}
turn() { lifecycle "$1" started; "$2"; lifecycle "$1" completed; }
settings() {
  subtype=success
  [ -n "${FAKE_CLAUDE_REFUSE:-}" ] && subtype=error
  printf '{"type":"control_response","response":{"subtype":"%s","request_id":"%s","error":"refused"}}\n' "$subtype" "$(request_of "$1")"
}
wake() { sed "s/{{session}}/$session/g" "$FAKE_CLAUDE_WAKE" | sed "$1"; }

interrupted() {
  printf '%s\n' '{"type":"control_response","response":{"subtype":"success","request_id":"ignored"}}'
  printf '%s\n' '{"type":"result","subtype":"error_during_execution","is_error":true,"errors":[],"usage":{"input_tokens":3,"output_tokens":1}}'
}

early() {
  printf '%s\n' '{"type":"result","subtype":"success","is_error":false,"result":"early","usage":{"input_tokens":5,"output_tokens":2}}'
}
aborted() {
  printf '%s\n' '{"type":"result","subtype":"error_during_execution","is_error":true,"terminal_reason":"aborted_streaming","errors":[],"usage":{"input_tokens":3,"output_tokens":1}}'
}
each() { for id in $ids; do lifecycle "$id" "$1"; done; }

tool_result() {
  printf '{"type":"user","message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"toolu_01","content":"%s","is_error":%s}]},"parent_tool_use_id":null}\n' "$2" "$1"
}

case "${FAKE_CLAUDE_MODE:-replay}" in
  replay) replay ;;
  linger) replay; fake_wait ;;
  stderr-exit) printf 'bad \377 byte\nerror: unknown option --effort\n' >&2; exit 1 ;;
  silent) exit 0 ;;
  warm|warm-wake)
    turn "$(uuid_of "$prompt")" replay
    if [ "$FAKE_CLAUDE_MODE" = warm-wake ]; then
      sleep 0.3
      wake '/^SPLIT$/,$d'
      (sleep 1; wake '1,/^SPLIT$/d') &
    fi
    while read -r line; do
      printf '%s\n' "$line" >> "$log/stdin"
      case "$line" in
        *'"subtype":"interrupt"'*) interrupted ;;
        *'"subtype":"set_model"'*|*'"subtype":"apply_flag_settings"'*) settings "$line" ;;
        *'"type":"user"'*)
          id=$(uuid_of "$line")
          lifecycle "$id" queued
          turn "$id" later
          ;;
      esac
    done
    ;;
  steer)
    lifecycle "$(uuid_of "$prompt")" started
    replay | sed '/^SPLIT$/,$d'
    plan="${FAKE_CLAUDE_STEER:-take}"
    ids=""
    n=0
    while [ "$n" -lt "${FAKE_CLAUDE_STEERS:-1}" ] && read -r line; do
      printf '%s\n' "$line" >> "$log/stdin"
      case "$line" in *'"subtype":"interrupt"'*) each started; interrupted; exit 0 ;; esac
      case "$line" in *'"subtype":"background_tasks"'* | *'"subtype":"stop_task"'*) continue ;; esac
      id=$(uuid_of "$line")
      ids="$ids $id"
      n=$((n + 1))
      [ "$plan" = quiet ] || lifecycle "$id" queued
    done
    case "$plan" in
      take) each started; replay | sed '1,/^SPLIT$/d' ;;
      abort) each started; aborted; replay | sed '1,/^SPLIT$/d' ;;
      late) early; each started; replay | sed '1,/^SPLIT$/d' ;;
      cancel) early; each cancelled ;;
      quiet) early ;;
    esac
    while read -r line; do printf '%s\n' "$line" >> "$log/stdin"; done
    ;;
  hang) fake_wait ;;
  interrupt)
    replay
    read -r control || exit 4
    printf '%s\n' "$control" >> "$log/stdin"
    case "$control" in *'"subtype":"interrupt"'*) ;; *) exit 5 ;; esac
    interrupted
    ;;
  approve|approve-wait)
    replay
    while read -r line; do
      printf '%s\n' "$line" >> "$log/stdin"
      case "$line" in
        *'"subtype":"interrupt"'*) interrupted; exit 0 ;;
        *'"behavior":"allow"'*) tool_result false ran ;;
        *'"behavior":"deny"'*) tool_result true denied ;;
        *) exit 6 ;;
      esac
      [ "$FAKE_CLAUDE_MODE" = approve ] || continue
      printf '%s\n' '{"type":"result","subtype":"success","is_error":false,"result":"done","usage":{"input_tokens":5,"output_tokens":2}}'
      exit 0
    done
    exit 7
    ;;
  stubborn)
    trap '' TERM
    replay
    sleep 60 &
    echo $! > "$log/grandchild"
    while :; do sleep 1; done
    ;;
esac
