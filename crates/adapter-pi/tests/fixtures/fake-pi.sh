#!/bin/sh
# Fake pi in RPC mode. Never the real one.
[ "$1" = --version ] && { echo 1.4.0; exit 0; }
# FAKE_PI_LOG_DIR: where args, cwd, stdin, pids and the guard extension go.
# FAKE_PI_FRAMES: jsonl replayed once the prompt is accepted; a WAIT line
#   logs the next stdin line before going on.
# FAKE_PI_MODE: turn | crash | silent | hang | interrupt | stubborn | handled | refuse | compact
#   | noguard (get_commands lacks the reference guard) | flood (2000 deltas, stubborn)
#   | commands (answers one get_commands, then exits on EOF)
#   | broken (bad bytes on stderr, exit 2) | stall (takes the prompt, replays, never answers).
# A SLEEP <seconds> frame line pauses the replay.
# FAKE_PI_SESSION_FILE: the sessionFile get_state reports.
# FAKE_PI_NEXT_FRAMES: frames for later turns; turn mode serves one per get_state.
# Tests set them in ./fake-pi.env (the turn cwd).

[ -f ./fake-pi.env ] && . ./fake-pi.env
log="${FAKE_PI_LOG_DIR:?}"
printf '%s\n' "$@" > "$log/args"
pwd > "$log/cwd"
echo $$ > "$log/pid"
echo $$ >> "$log/spawns"

mode="${FAKE_PI_MODE:-turn}"
session=""
prev=""
for arg in "$@"; do
  [ "$prev" = --session-id ] && session="$arg"
  [ "$prev" = --extension ] && cp "$arg" "$log/extension.ts"
  prev="$arg"
done

emit() { printf '%s\n' "$1"; }
take() { read -r line || exit 3; printf '%s\n' "$line" >> "$log/stdin"; }
drain() { while read -r line; do printf '%s\n' "$line" >> "$log/stdin"; done; }
replay() {
  while IFS= read -r frame <&3; do
    case "$frame" in
      WAIT) take ;;
      SLEEP*) sleep "${frame#SLEEP }" ;;
      *) printf '%s\n' "$frame" ;;
    esac
  done 3< "$FAKE_PI_FRAMES"
}

if [ "$mode" = broken ]; then
  printf 'Error: \377 bad model "x"\nstartup failed\n' >&2
  exit 2
fi

if [ "$mode" = hang ]; then
  sleep 60 &
  echo $! > "$log/grandchild"
  exec sleep 60
fi

if [ "$mode" = commands ]; then
  take
  emit '{"id":"zenro-commands","type":"response","command":"get_commands","success":true,"data":{"commands":[{"name":"fix-tests","description":"Fix failing tests","source":"prompt"},{"name":"skill:pdf","source":"skill"}]}}'
  drain
  exit 0
fi

turns=0
while :; do
if [ $turns -gt 0 ]; then
  read -r line || exit 0
  printf '%s\n' "$line" >> "$log/stdin"
  case "$line" in *'"type":"get_state"'*) ;; *) drain; exit 0 ;; esac
  FAKE_PI_FRAMES="${FAKE_PI_NEXT_FRAMES:-$FAKE_PI_FRAMES}"
else
  take
fi
case "$line" in *'"type":"get_state"'*) ;; *) exit 4 ;; esac
emit "{\"id\":\"zenro-state\",\"type\":\"response\",\"command\":\"get_state\",\"success\":true,\"data\":{\"sessionId\":\"$session\",\"sessionFile\":\"${FAKE_PI_SESSION_FILE:-}\",\"model\":{\"provider\":\"anthropic\",\"id\":\"claude-fake\"},\"isStreaming\":false,\"messageCount\":0}}"

take
case "$line" in *'"type":"get_commands"'*)
  guard='{"name":"zenro-reference-guard","source":"extension"}'
  [ "$mode" = noguard ] && guard='{"name":"other","source":"extension"}'
  emit "{\"id\":\"zenro-commands\",\"type\":\"response\",\"command\":\"get_commands\",\"success\":true,\"data\":{\"commands\":[$guard]}}"
  [ "$mode" = noguard ] && { drain; exit 0; }
  take
  ;;
esac
case "$line" in *'"type":"prompt"'*|*'"type":"compact"'*) ;; *) exit 5 ;; esac
[ "$mode" = silent ] && exit 0
[ "$mode" = stall ] && { trap '' TERM; replay; while :; do sleep 1; done; }

prompt_reply() {
  emit "{\"id\":\"zenro-prompt\",\"type\":\"response\",\"command\":\"prompt\",$1}"
}

case "$mode" in
  refuse) prompt_reply '"success":false,"error":"No API key for anthropic"'; drain; exit 0 ;;
  handled) prompt_reply '"success":true,"data":{"disposition":"handled"}'; drain; exit 0 ;;
  compact) replay; drain; exit 0 ;;
esac

prompt_reply '"success":true,"data":{"disposition":"started"}'

case "$mode" in
  turn) replay; turns=$((turns + 1)) ;;
  crash) replay; exit 0 ;;
  interrupt)
    replay
    take
    case "$line" in *'"type":"clear_queue"'*) ;; *) exit 6 ;; esac
    take
    case "$line" in *'"type":"abort"'*) ;; *) exit 7 ;; esac
    emit '{"type":"message_end","message":{"role":"assistant","content":[],"stopReason":"aborted"}}'
    emit '{"type":"agent_settled","aborted":true}'
    emit '{"id":"zenro-abort","type":"response","command":"abort","success":true}'
    drain
    exit 0
    ;;
  stubborn)
    trap '' TERM
    replay
    sleep 60 &
    echo $! > "$log/grandchild"
    while :; do sleep 1; done
    ;;
  flood)
    trap '' TERM
    replay
    i=0
    while [ $i -lt 2000 ]; do
      emit '{"type":"message_update","assistantMessageEvent":{"type":"text_delta","contentIndex":0,"delta":"x"}}'
      i=$((i + 1))
    done
    while :; do sleep 1; done
    ;;
esac
done
