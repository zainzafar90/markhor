#!/bin/sh
# Fake Codex app-server. Never the real one.
# FAKE_CODEX_LOG_DIR: where args, cwd, stdin and pids go.
# FAKE_CODEX_FRAMES: jsonl replayed after turn/start; {{thread}} becomes the id.
# FAKE_CODEX_MODE: turn | crash | silent | hang | approval | interrupt | stubborn.
# Tests set them in ./fake-codex.env (the turn cwd).

[ -f ./fake-codex.env ] && . ./fake-codex.env
log="${FAKE_CODEX_LOG_DIR:?}"
printf '%s\n' "$@" > "$log/args"
pwd > "$log/cwd"
echo $$ > "$log/pid"

mode="${FAKE_CODEX_MODE:-turn}"
thread="019a0000-0000-7000-8000-00000000c0de"

emit() { printf '%s\n' "$1"; }
rid() { printf '%s' "$1" | sed 's/^{"id":\([0-9]*\).*/\1/'; }
take() { read -r line || exit 3; printf '%s\n' "$line" >> "$log/stdin"; }
replay() { sed "s/{{thread}}/$thread/g" "$FAKE_CODEX_FRAMES"; }

[ "$mode" = hang ] && exec sleep 60

take
case "$line" in *'"method":"initialize"'*) ;; *) exit 4 ;; esac
emit "{\"id\":$(rid "$line"),\"result\":{\"userAgent\":\"fake-codex/0.164.0\"}}"

take
take
case "$line" in
  *'"method":"thread/resume"'*) thread=$(printf '%s' "$line" | sed 's/.*"threadId":"\([^"]*\)".*/\1/') ;;
esac
emit "{\"id\":$(rid "$line"),\"result\":{\"thread\":{\"id\":\"$thread\"},\"model\":\"gpt-5.5-codex\"}}"

take
[ "$mode" = silent ] && exit 0
emit "{\"id\":$(rid "$line"),\"result\":{\"turn\":{\"id\":\"turn-1\",\"status\":\"inProgress\"}}}"

case "$mode" in
  turn)
    replay
    while read -r line; do printf '%s\n' "$line" >> "$log/stdin"; done
    ;;
  crash) replay ;;
  approval)
    emit "{\"id\":100,\"method\":\"item/commandExecution/requestApproval\",\"params\":{\"threadId\":\"$thread\",\"turnId\":\"turn-1\",\"itemId\":\"call-1\",\"command\":\"rm -rf /tmp/zenro-x\"}}"
    take
    replay
    ;;
  interrupt)
    replay
    take
    case "$line" in *'"method":"turn/interrupt"'*'"turnId":"turn-1"'*) ;; *) exit 5 ;; esac
    emit "{\"id\":$(rid "$line"),\"result\":{}}"
    emit "{\"method\":\"turn/completed\",\"params\":{\"threadId\":\"$thread\",\"turn\":{\"id\":\"turn-1\",\"status\":\"interrupted\"}}}"
    ;;
  stubborn)
    trap '' TERM
    replay
    sleep 60 &
    echo $! > "$log/grandchild"
    while :; do sleep 1; done
    ;;
esac
