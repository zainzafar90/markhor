#!/bin/sh
# Fake Claude CLI. Never the real one.
# FAKE_CLAUDE_LOG_DIR: where args, cwd, stdin and pids go.
# FAKE_CLAUDE_FRAMES: jsonl to replay; {{session}} becomes the id.
# FAKE_CLAUDE_MODE: replay | silent | hang | interrupt | stubborn | deaf.
# Tests set them in ./fake-claude.env (the turn cwd).

[ -f ./fake-claude.env ] && . ./fake-claude.env
log="${FAKE_CLAUDE_LOG_DIR:?}"
printf '%s\n' "$@" > "$log/args"
pwd > "$log/cwd"
echo $$ > "$log/pid"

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

case "${FAKE_CLAUDE_MODE:-replay}" in
  replay) replay ;;
  silent) exit 0 ;;
  hang) exec sleep 60 ;;
  interrupt)
    replay
    read -r control || exit 4
    printf '%s\n' "$control" >> "$log/stdin"
    case "$control" in *'"subtype":"interrupt"'*) ;; *) exit 5 ;; esac
    printf '%s\n' '{"type":"control_response","response":{"subtype":"success","request_id":"ignored"}}'
    printf '%s\n' '{"type":"result","subtype":"error_during_execution","is_error":true,"errors":[],"usage":{"input_tokens":3,"output_tokens":1}}'
    ;;
  stubborn)
    trap '' TERM
    replay
    sleep 60 &
    echo $! > "$log/grandchild"
    while :; do sleep 1; done
    ;;
esac
