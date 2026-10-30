#!/bin/sh
# Fake cursor-agent in print mode. Never the real one.
# Frames follow the stream-json writer in cursor-agent 2025.09.12 (PROTOCOL.md).
[ "$1" = --version ] && { echo 2025.09.12-4852336; exit 0; }
[ "$1" = --list-models ] && { cat "$(dirname "$0")/list-models.txt"; exit 0; }
# FAKE_CURSOR_LOG_DIR: where args, cwd, pid, prompt, env and stdin go.
# FAKE_CURSOR_FRAMES: jsonl replayed once started; a SLEEP <seconds> line pauses.
# FAKE_CURSOR_MODE: turn | crash | silent | auth | hang | interrupt | stubborn | flood
#   | refuse (stderr line, exit 2) | broken (bad bytes on stderr, exit 2)
#   | leak (exit 0 while a tool in its own group keeps writing to stdout).
# Tests set them in ./fake-cursor.env (the turn cwd).

[ -f ./fake-cursor.env ] && . ./fake-cursor.env
log="${FAKE_CURSOR_LOG_DIR:?}"
. "$(dirname "$0")/../../../server/tests/support/fake-agent-lifetime.sh"

printf '%s\n' "$@" > "$log/args"
pwd > "$log/cwd"
echo $$ > "$log/pid"
echo "config=${CURSOR_CONFIG_DIR:-} origin=${MARKHOR_ORIGIN:-}" > "$log/env"

mode="${FAKE_CURSOR_MODE:-turn}"
emit() { printf '%s\n' "$1"; }
replay() {
  while IFS= read -r frame <&3; do
    case "$frame" in
      SLEEP*) sleep "${frame#SLEEP }" ;;
      *) emit "$frame" ;;
    esac
  done 3< "${FAKE_CURSOR_FRAMES:?}"
}

# like the real CLI: a non-tty stdin is read to EOF and replaces the prompt
cat > "$log/stdin"
prompt=""
seen_dashes=""
for arg in "$@"; do
  [ -n "$seen_dashes" ] && prompt="$arg"
  [ "$arg" = -- ] && seen_dashes=1
done
[ -s "$log/stdin" ] && prompt="$(cat "$log/stdin")"
printf '%s' "$prompt" > "$log/prompt"

case "$mode" in
  auth)
    echo "Authentication required to use Cursor Agent. Please run 'cursor-agent login' to authenticate." >&2
    exit 1 ;;
  refuse) echo "Error: model not available" >&2; exit 2 ;;
  broken) printf 'Error: \377 bad model\n' >&2; exit 2 ;;
  silent) exit 0 ;;
  leak)
    replay
    set -m
    while :; do
      emit '{"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"x"}]},"session_id":"fake-session"}'
    done &
    echo $! > "$log/flooder"
    exit 0 ;;
  hang) sleep 60 & echo $! > "$log/grandchild"; wait ;;
  crash) replay; exit 1 ;;
  interrupt)
    trap 'echo "Operation cancelled" >&2; exit 130' INT
    replay
    sleep 60 &
    wait $!
    ;;
  stubborn)
    trap '' INT TERM
    replay
    sleep 60 &
    echo $! > "$log/grandchild"
    while :; do sleep 1; done
    ;;
  flood)
    trap '' INT TERM
    replay
    i=0
    while [ $i -lt 2000 ]; do
      emit '{"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"x"}]},"session_id":"fake-session"}'
      i=$((i + 1))
    done
    while :; do sleep 1; done
    ;;
  *) replay ;;
esac
