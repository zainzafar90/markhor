#!/bin/sh
# Fake Claude CLI. Never the real one.
# FAKE_CLAUDE_LOG_DIR: where args, cwd, stdin and pids go.
# FAKE_CLAUDE_FRAMES: jsonl to replay; {{session}} becomes the id.
# FAKE_CLAUDE_MODE: replay | silent | hang | interrupt | stubborn | deaf
#   | approve (finish after one decision) | approve-wait (finish on interrupt)
#   | warm (replay per stdin message until EOF).
# Tests set them in ./fake-claude.env (the turn cwd).

[ -f ./fake-claude.env ] && . ./fake-claude.env
log="${FAKE_CLAUDE_LOG_DIR:?}"
printf '%s\n' "$@" > "$log/args"
pwd > "$log/cwd"
echo $$ > "$log/pid"
echo $$ >> "$log/spawns"

session=""
while [ "$#" -gt 0 ]; do
  case "$1" in
    --session-id|--resume) shift; session="$1" ;;
  esac
  shift
done

[ "${FAKE_CLAUDE_MODE:-}" = deaf ] && exit 0

read -r prompt || exit 3
printf '%s\n' "$prompt" >> "$log/stdin"

replay() { sed "s/{{session}}/$session/g" "$FAKE_CLAUDE_FRAMES"; }

interrupted() {
  printf '%s\n' '{"type":"control_response","response":{"subtype":"success","request_id":"ignored"}}'
  printf '%s\n' '{"type":"result","subtype":"error_during_execution","is_error":true,"errors":[],"usage":{"input_tokens":3,"output_tokens":1}}'
}

tool_result() {
  printf '{"type":"user","message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"toolu_01","content":"%s","is_error":%s}]},"parent_tool_use_id":null}\n' "$2" "$1"
}

case "${FAKE_CLAUDE_MODE:-replay}" in
  replay) replay ;;
  silent) exit 0 ;;
  warm)
    replay
    while read -r line; do
      printf '%s\n' "$line" >> "$log/stdin"
      case "$line" in
        *'"subtype":"interrupt"'*) interrupted ;;
        *) replay ;;
      esac
    done
    ;;
  hang) exec sleep 60 ;;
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
