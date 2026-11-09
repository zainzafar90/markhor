#!/bin/sh
# Fake Claude whose first process runs a wake turn after its prompt.
# The wake waits for wake-continue in the log dir, then enters plan mode;
# FAKE_CLAUDE_WAKE_BUSY adds background work, FAKE_CLAUDE_WAKE_APPROVAL_RESULT
# asks an approval first, and either _RESULT variable waits for one stdin line.

[ "${1:-}" = --version ] && { echo '2.1.319 (Claude Code)'; exit 0; }
. ./fake-claude.env
log="${FAKE_CLAUDE_LOG_DIR:?}"
. "$(dirname "$0")/../../../server/tests/support/fake-agent-lifetime.sh"
printf '%s\n' "$@" > "$log/args"
session=''

while [ "$#" -gt 0 ]; do
  case "$1" in
    --session-id|--resume) shift; session="$1" ;;
  esac
  shift
done

echo $$ > "$log/pid"
echo $$ >> "$log/spawns"
read -r prompt || exit 3
printf '%s\n' "$prompt" >> "$log/stdin"
sed "s/{{session}}/$session/g" "$FAKE_CLAUDE_FRAMES"

spawned="$(wc -l < "$log/spawns")"

if [ "$spawned" -eq 1 ] || { [ -n "${FAKE_CLAUDE_WAKE_AGAIN:-}" ] && [ "$spawned" -eq 2 ]; }; then
  printf '{"type":"system","subtype":"init","session_id":"%s","model":"wake-model"}\n' "$session"

  if [ -n "${FAKE_CLAUDE_WAKE_APPROVAL_RESULT:-}" ]; then
    printf '%s\n' '{"type":"control_request","request_id":"wake-approval","request":{"subtype":"can_use_tool","tool_name":"Bash","input":{"command":"true"},"tool_use_id":"wake-tool"}}'
  fi

  touch "$log/wake-started"

  if [ -n "${FAKE_CLAUDE_WAKE_INTERRUPT_RESULT:-}${FAKE_CLAUDE_WAKE_APPROVAL_RESULT:-}" ]; then
    read -r interrupted || exit 4
    printf '%s\n' "$interrupted" >> "$log/stdin"
    touch "$log/interrupt-seen"
  else
    while [ ! -f "$log/wake-continue" ]; do sleep 0.01; done

    printf '%s\n' '{"type":"assistant","message":{"content":[{"type":"tool_use","id":"mode-change","name":"EnterPlanMode","input":{}}]}}'
  fi

  if [ -n "${FAKE_CLAUDE_WAKE_BUSY:-}" ]; then
    printf '%s\n' '{"type":"system","subtype":"background_tasks_changed","tasks":[{"id":"job"}]}'
  fi

  printf '%s\n' '{"type":"result","subtype":"success","usage":{"input_tokens":900,"output_tokens":90}}'
  touch "$log/wake-finished"
fi

while read -r line; do
  printf '%s\n' "$line" >> "$log/stdin"

  case "$line" in
    *'"type":"user"'*) sed "s/{{session}}/$session/g" "$FAKE_CLAUDE_FRAMES" ;;
  esac
done
