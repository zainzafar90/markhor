#!/bin/sh
# Fake pi in RPC mode. Never the real one.
# FAKE_PI_LOG_DIR: where args, cwd, stdin, pids and the guard extension go.
# FAKE_PI_FRAMES: jsonl replayed once the prompt is accepted; a WAIT line
#   logs the next stdin line before going on.
# FAKE_PI_MODE: turn | crash | silent | hang | interrupt | stubborn | handled | refuse
#   | noguard (get_commands lacks the reference guard) | flood (2000 deltas, stubborn)
#   | detached | detached-crash (a tool in its own process group, like pi's bash).
# FAKE_PI_SESSION_FILE: the sessionFile get_state reports.
# Tests set them in ./fake-pi.env (the turn cwd).

[ -f ./fake-pi.env ] && . ./fake-pi.env
log="${FAKE_PI_LOG_DIR:?}"
printf '%s\n' "$@" > "$log/args"
pwd > "$log/cwd"
echo $$ > "$log/pid"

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
    if [ "$frame" = WAIT ]; then take; else printf '%s\n' "$frame"; fi
  done 3< "$FAKE_PI_FRAMES"
}

[ "$mode" = hang ] && exec sleep 60

take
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
case "$line" in *'"type":"prompt"'*) ;; *) exit 5 ;; esac
[ "$mode" = silent ] && exit 0

prompt_reply() {
  emit "{\"id\":\"zenro-prompt\",\"type\":\"response\",\"command\":\"prompt\",$1}"
}

case "$mode" in
  refuse) prompt_reply '"success":false,"error":"No API key for anthropic"'; drain; exit 0 ;;
  handled) prompt_reply '"success":true,"data":{"disposition":"handled"}'; drain; exit 0 ;;
esac

prompt_reply '"success":true,"data":{"disposition":"started"}'

case "$mode" in
  turn) replay; drain ;;
  crash) replay ;;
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
  detached|detached-crash)
    replay
    emit '{"type":"tool_execution_start","toolCallId":"t1","toolName":"bash","args":{"command":"sleep 60"}}'
    perl -e 'setpgrp(0, 0); exec @ARGV' sleep 60 < /dev/null > /dev/null 2>&1 &
    echo $! > "$log/detached"
    sleep 1
    [ "$mode" = detached-crash ] && exit 1
    trap '' TERM
    while :; do sleep 1; done
    ;;
esac
