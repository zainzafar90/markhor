#!/bin/sh
# Fake `opencode models`; cwd files: models-out (stdout), models-mode (fail|fail-once|hang|huge); logs args, pid and runs.
printf '%s\n' "$@" > models-args
echo run >> models-runs
echo $$ > models-pid
case "$(cat models-mode 2>/dev/null)" in
  fail) echo "Error: no providers" >&2; exit 3 ;;
  fail-once)
    if [ "$(wc -l < models-runs)" -lt 2 ]; then echo "database is locked" >&2; exit 1; fi
    cat models-out ;;
  hang) sleep 60 ;;
  huge) yes opencode/model-with-a-long-name-for-the-output-cap ;;
  *) cat models-out ;;
esac
