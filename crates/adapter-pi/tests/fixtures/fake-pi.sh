#!/bin/sh
# Fake pi in RPC mode. Never the real one.
[ "$1" = --version ] && { echo 1.4.0; exit 0; }
# FAKE_PI_LOG_DIR: where args, cwd, stdin, pids and the guard extension go.
# FAKE_PI_FRAMES: jsonl replayed once the prompt is accepted; a WAIT line
#   logs the next stdin line before going on.
# FAKE_PI_MODE: turn | crash | silent | hang | interrupt | stubborn | handled | refuse | compact
#   | noguard (get_commands lacks the reference guard) | flood (2000 deltas, stubborn)
#   | commands (answers one get_commands, then exits on EOF)
#   | broken (bad bytes on stderr, exit 2) | stall (takes the prompt, replays, never answers)
#   | idless (refuses the prompt in a response without an id).
# A SLEEP <seconds> frame line pauses the replay.
# FAKE_PI_SESSION_FILE: the sessionFile get_state reports.
# FAKE_PI_NEXT_FRAMES: frames for later turns; turn mode serves one per get_state.
# FAKE_PI_PARKED_FRAMES: replayed once after the first turn, while parked; a STATE
#   line answers the next turn's get_state there. BUSY_STATE answers it with
#   FAKE_PI_BUSY_STATE, START_STATE and DIALOG_STATE after an agent_start or a
#   dialog; FOREIGN_STATE answers for another session.
# Tests set them in ./fake-pi.env (the turn cwd).

[ -f ./fake-pi.env ] && . ./fake-pi.env
log="${FAKE_PI_LOG_DIR:?}"
. "$(dirname "$0")/../../../server/tests/support/fake-agent-lifetime.sh"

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
state_reply() {
  emit "{\"id\":\"markhor-state\",\"type\":\"response\",\"command\":\"get_state\",\"success\":true,\"data\":{\"sessionId\":\"$session\",\"sessionFile\":\"${FAKE_PI_SESSION_FILE:-}\",\"model\":{\"provider\":\"anthropic\",\"id\":\"claude-fake\"},\"isStreaming\":false,\"isCompacting\":false,\"pendingMessageCount\":0,\"messageCount\":0${state_extra:-}}}"
}
# dialog replies between turns are logged and skipped
read_state() {
  while read -r line; do
    printf '%s\n' "$line" >> "$log/stdin"
    case "$line" in
      *'"type":"get_state"'*) return 0 ;;
      *'"type":"extension_ui_response"'*) ;;
      *) drain; exit 0 ;;
    esac
  done
  exit 0
}
parked_replay() {
  while IFS= read -r frame <&3; do
    case "$frame" in
      STATE) read_state; state_reply; answered=1 ;;
      BUSY_STATE|START_STATE|DIALOG_STATE)
        read_state
        [ "$frame" = START_STATE ] && emit '{"type":"agent_start"}'
        [ "$frame" = DIALOG_STATE ] && emit '{"type":"extension_ui_request","id":"wake-ask","method":"confirm","title":"Wake approval"}'
        state_extra=",${FAKE_PI_BUSY_STATE:?}"
        state_reply
        state_extra=""
        ;;
      FOREIGN_STATE) session=foreign; read_state; state_reply; answered=1 ;;
      SLEEP*) sleep "${frame#SLEEP }" ;;
      *) printf '%s\n' "$frame" ;;
    esac
  done 3< "$FAKE_PI_PARKED_FRAMES"
  FAKE_PI_PARKED_FRAMES=""
}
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
  fake_wait
  exit 0
fi

if [ "$mode" = commands ]; then
  take
  emit '{"id":"markhor-commands","type":"response","command":"get_commands","success":true,"data":{"commands":[{"name":"fix-tests","description":"Fix failing tests","source":"prompt"},{"name":"skill:pdf","source":"skill"}]}}'
  drain
  exit 0
fi

turns=0
answered=""
while :; do
if [ -n "$answered" ]; then
  answered=""
elif [ $turns -gt 0 ]; then
  read_state
  state_reply
else
  take
  case "$line" in *'"type":"get_state"'*) ;; *) exit 4 ;; esac
  state_reply
fi
[ $turns -gt 0 ] && FAKE_PI_FRAMES="${FAKE_PI_NEXT_FRAMES:-$FAKE_PI_FRAMES}"

take
case "$line" in *'"type":"get_state"'*) state_reply; take ;; esac
case "$line" in *'"type":"get_commands"'*)
  guard='{"name":"markhor-reference-guard","source":"extension"}'
  [ "$mode" = noguard ] && guard='{"name":"other","source":"extension"}'
  emit "{\"id\":\"markhor-commands\",\"type\":\"response\",\"command\":\"get_commands\",\"success\":true,\"data\":{\"commands\":[$guard]}}"
  [ "$mode" = noguard ] && { drain; exit 0; }
  take
  ;;
esac
case "$line" in *'"type":"prompt"'*|*'"type":"compact"'*) ;; *) exit 5 ;; esac
[ "$mode" = silent ] && exit 0
[ "$mode" = stall ] && { trap '' TERM; replay; while :; do sleep 1; done; }

prompt_reply() {
  emit "{\"id\":\"markhor-prompt\",\"type\":\"response\",\"command\":\"prompt\",$1}"
}

case "$mode" in
  refuse) prompt_reply '"success":false,"error":"No API key for anthropic"'; drain; exit 0 ;;
  handled) prompt_reply '"success":true,"data":{"disposition":"handled"}'; drain; exit 0 ;;
  idless) emit '{"type":"response","command":"prompt","success":false,"error":"Agent is busy"}'; drain; exit 0 ;;
  compact) replay; drain; exit 0 ;;
esac

prompt_reply '"success":true,"data":{"disposition":"started"}'

case "$mode" in
  turn)
    replay
    turns=$((turns + 1))
    [ -n "${FAKE_PI_PARKED_FRAMES:-}" ] && parked_replay
    ;;
  crash) replay; exit 0 ;;
  interrupt)
    replay
    take
    case "$line" in *'"type":"clear_queue"'*) ;; *) exit 6 ;; esac
    take
    case "$line" in *'"type":"abort"'*) ;; *) exit 7 ;; esac
    emit '{"type":"message_end","message":{"role":"assistant","content":[],"stopReason":"aborted"}}'
    emit '{"type":"agent_settled","aborted":true}'
    emit '{"id":"markhor-abort","type":"response","command":"abort","success":true}'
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
