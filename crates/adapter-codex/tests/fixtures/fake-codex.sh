#!/bin/sh
# Fake Codex app-server. Never the real one.
# FAKE_CODEX_LOG_DIR: where args, cwd, stdin and pids go.
# FAKE_CODEX_FRAMES: jsonl replayed after turn/start; {{thread}} becomes the id,
#   a WAIT line logs the next stdin line before going on, SLEEP n pauses; frames
#   after a WAIT get its id as {{id}} and its clientUserMessageId as {{client}}.
# FAKE_CODEX_USER_AGENT, FAKE_CODEX_STDERR, FAKE_CODEX_EXIT (crash mode),
#   FAKE_CODEX_RESUME_ERROR: the first thread/resume fails with it.
# FAKE_CODEX_PERSISTED_EFFORT, FAKE_CODEX_CONFIG_EFFORT: effort kept on resume, in config.
# FAKE_CODEX_MODE: turn | crash | silent | hang | interrupt | early | refuse | stubborn |
#   history | probe | warm. early refuses interrupts until turn/started; refuse always.
#   warm answers each later turn/start, replaying FAKE_CODEX_WARM_FRAMES.
#   history answers the request after initialized with FAKE_CODEX_FRAMES,
#   {{id}} becoming its id, then logs stdin.
#   probe answers each later request with the next FAKE_CODEX_FRAMES line.
# FAKE_CODEX_PENDING_FRAMES: replayed before the turn/start reply.
# Tests set them in ./fake-codex.env (the turn cwd).

[ -f ./fake-codex.env ] && . ./fake-codex.env
log="${FAKE_CODEX_LOG_DIR:?}"
. "$(dirname "$0")/../../../server/tests/support/fake-agent-lifetime.sh"

printf '%s\n' "$@" > "$log/args"
pwd > "$log/cwd"
echo $$ > "$log/pid"
echo $$ >> "$log/spawns"

mode="${FAKE_CODEX_MODE:-turn}"
thread="019a0000-0000-7000-8000-00000000c0de"

emit() { printf '%s\n' "$1"; }
rid() { printf '%s' "$1" | sed 's/^{"id":\([0-9]*\).*/\1/'; }
take() {
  read -r line || exit 3
  case "$line" in *'"method":"mcpServerStatus/list"'*) take; return ;; esac
  printf '%s\n' "$line" >> "$log/stdin"
}
nid() { printf '%s' "$1" | sed -n 's/^{"id":\([0-9]*\),.*/\1/p'; }
cid() { printf '%s' "$1" | sed -n 's/.*"clientUserMessageId":"\([0-9a-f-]*\)".*/\1/p'; }
replay() {
  id=; client=
  while IFS= read -r frame <&3; do
    if [ "$frame" = WAIT ]; then
      take; id=$(nid "$line"); client=$(cid "$line")
    elif [ "${frame#SLEEP }" != "$frame" ]; then sleep "${frame#SLEEP }"
    else
      printf '%s\n' "$frame" | sed -e "s/{{thread}}/$thread/g" -e "s/{{id}}/$id/g" -e "s/{{client}}/$client/g"
    fi
  done 3< "$FAKE_CODEX_FRAMES"
}

[ -n "${FAKE_CODEX_STDERR:-}" ] && printf '%s\n\377\376 bad bytes\nlast line\n' "$FAKE_CODEX_STDERR" >&2
if [ "$mode" = hang ]; then
  fake_wait
  exit 0
fi

take
case "$line" in *'"method":"initialize"'*) ;; *) exit 4 ;; esac
emit "{\"id\":$(rid "$line"),\"result\":{\"userAgent\":\"${FAKE_CODEX_USER_AGENT:-fake-codex/0.164.0}\"}}"

if [ "$mode" = probe ]; then
  exec 3< "$FAKE_CODEX_FRAMES"
  while read -r line; do
    printf '%s\n' "$line" >> "$log/stdin"
    case "$line" in
      '{"id":'*) IFS= read -r reply <&3 || exit 6; printf '%s\n' "$reply" | sed "s/{{id}}/$(rid "$line")/g" ;;
    esac
  done
  exit 0
fi

if [ "$mode" = history ]; then
  take
  take
  sed "s/{{id}}/$(rid "$line")/g" "$FAKE_CODEX_FRAMES"
  while read -r line; do printf '%s\n' "$line" >> "$log/stdin"; done
  exit 0
fi

listed="${FAKE_CODEX_LISTED_DEFAULT:-gpt-5.5-codex}"
lookups() {
  while :; do
    case "$line" in
      *'"method":"config/read"'*)
        configured=null; effort=null
        [ -n "${FAKE_CODEX_CONFIG_MODEL:-}" ] && configured="\"$FAKE_CODEX_CONFIG_MODEL\""
        [ -n "${FAKE_CODEX_CONFIG_EFFORT:-}" ] && effort="\"$FAKE_CODEX_CONFIG_EFFORT\""
        emit "{\"id\":$(rid "$line"),\"result\":{\"config\":{\"model\":$configured,\"model_reasoning_effort\":$effort},\"origins\":{}}}"
        take
        ;;
      *'"method":"model/list"'*)
        emit "{\"id\":$(rid "$line"),\"result\":{\"data\":[{\"id\":\"gpt-5.5\",\"model\":\"gpt-5.5\",\"displayName\":\"GPT-5.5\",\"isDefault\":false,\"defaultReasoningEffort\":\"low\"},{\"id\":\"$listed\",\"model\":\"$listed\",\"displayName\":\"Listed default\",\"isDefault\":true,\"defaultReasoningEffort\":\"medium\"}],\"nextCursor\":null}}"
        take
        ;;
      *) break ;;
    esac
  done
}
take
take
lookups

case "${FAKE_CODEX_RESUME_ERROR:+x}$line" in x*'"method":"thread/resume"'*)
  emit "{\"id\":$(rid "$line"),\"error\":{\"code\":-32600,\"message\":\"$FAKE_CODEX_RESUME_ERROR\"}}"
  take
  case "$line" in *'"method":"thread/unarchive"'*)
    emit "{\"id\":$(rid "$line"),\"result\":{}}"
    take
    ;;
  esac
  case "$line" in *'"method":"thread/start"'*) thread="019a0000-0000-7000-8000-00000000f4e5" ;; esac
  ;;
esac

[ -n "${FAKE_CODEX_FORK_ERROR:-}" ] && case "$line" in *'"method":"thread/fork"'*)
  emit "{\"id\":$(rid "$line"),\"error\":{\"code\":-32600,\"message\":\"$FAKE_CODEX_FORK_ERROR\"}}"; exit 0 ;; esac

# like Codex: a resume without a model keeps the persisted one
model="${FAKE_CODEX_CONFIG_MODEL:-$listed}"
case "$line" in
  *'"method":"thread/resume"'*)
    thread=$(printf '%s' "$line" | sed 's/.*"threadId":"\([^"]*\)".*/\1/')
    model="${FAKE_CODEX_PERSISTED_MODEL:-$model}"
    settings="${FAKE_CODEX_PERSISTED_SETTINGS:-persisted}"
    effort="${FAKE_CODEX_PERSISTED_EFFORT:+\"$FAKE_CODEX_PERSISTED_EFFORT\"}"
    # resume overrides drop persisted provider and effort
    case "$line" in *'"model":"'*)
      model=$(printf '%s' "$line" | sed 's/.*"model":"\([^"]*\)".*/\1/')
      settings="${FAKE_CODEX_CONFIG_SETTINGS:-config}"
      effort=
      ;;
    esac
    printf '%s\n' "$settings" > "$log/resumed-settings"
    ;;
esac
emit "{\"id\":$(rid "$line"),\"result\":{\"thread\":{\"id\":\"$thread\"},\"model\":\"$model\",\"reasoningEffort\":${effort:-null}}}"

take
lookups
[ "$mode" = silent ] && exit 0
if [ -n "${FAKE_CODEX_PENDING_FRAMES:-}" ]; then
  frames="$FAKE_CODEX_FRAMES"
  FAKE_CODEX_FRAMES="$FAKE_CODEX_PENDING_FRAMES"
  replay
  FAKE_CODEX_FRAMES="$frames"
fi

emit "{\"id\":$(rid "$line"),\"result\":{\"turn\":{\"id\":\"turn-1\",\"status\":\"inProgress\"}}}"

case "$mode" in
  turn)
    replay
    while read -r line; do printf '%s\n' "$line" >> "$log/stdin"; done
    ;;
  crash) replay; exit "${FAKE_CODEX_EXIT:-0}" ;;
  warm)
    replay
    turn=1
    while take; do
      case "$line" in *'"method":"turn/start"'*) ;; *) continue ;; esac
      turn=$((turn + 1))
      emit "{\"id\":$(rid "$line"),\"result\":{\"turn\":{\"id\":\"turn-$turn\",\"status\":\"inProgress\"}}}"
      FAKE_CODEX_FRAMES="${FAKE_CODEX_WARM_FRAMES:?}"
      replay
    done
    ;;
  interrupt)
    replay
    take
    case "$line" in *'"method":"turn/interrupt"'*'"turnId":"turn-1"'*) ;; *) exit 5 ;; esac
    emit "{\"id\":$(rid "$line"),\"result\":{}}"
    emit "{\"method\":\"turn/completed\",\"params\":{\"threadId\":\"$thread\",\"turn\":{\"id\":\"turn-1\",\"status\":\"interrupted\"}}}"
    ;;
  early)
    # like Codex 0.159: no interrupt before turn/started
    exec 4<&0
    while read -r line; do printf '%s\n' "$line" >> "$log/stdin"; done <&4 &
    sleep 1
    if grep -q '"turn/interrupt"' "$log/stdin"; then
      emit '{"id":4,"error":{"code":-32600,"message":"no active turn to interrupt"}}'
      wait; exit 0
    fi
    replay
    until grep -q '"turn/interrupt"' "$log/stdin"; do sleep 0.1; done
    echo yes > "$log/interrupted"
    emit '{"id":4,"result":{}}'
    emit "{\"method\":\"turn/completed\",\"params\":{\"threadId\":\"$thread\",\"turn\":{\"id\":\"turn-1\",\"status\":\"interrupted\"}}}"
    wait
    ;;
  refuse)
    replay
    take
    emit "{\"id\":$(rid "$line"),\"error\":{\"code\":-32600,\"message\":\"no active turn to interrupt\"}}"
    while :; do sleep 1; done
    ;;
  stubborn)
    trap '' TERM
    replay
    sleep 60 &
    echo $! > "$log/grandchild"
    while :; do sleep 1; done
    ;;
esac
