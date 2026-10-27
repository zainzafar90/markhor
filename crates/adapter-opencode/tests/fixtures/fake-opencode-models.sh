#!/bin/sh
# Fake `opencode models`; cwd files: models-out (stdout), models-mode (fail|hang|huge); logs args and pid.
printf '%s\n' "$@" > models-args
echo $$ > models-pid
case "$(cat models-mode 2>/dev/null)" in
  fail) echo "Error: no providers" >&2; exit 3 ;;
  hang) sleep 60 ;;
  huge) yes opencode/model-with-a-long-name-for-the-output-cap ;;
  *) cat models-out ;;
esac
