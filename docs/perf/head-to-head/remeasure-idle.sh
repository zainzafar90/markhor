#!/usr/bin/env bash
# Re-measures idle footprint for every app with the fixed sampler.
# Prints one median line per measurement (last 10 of 20 samples, 3 s apart).
set -uo pipefail
S=$(cd "$(dirname "$0")" && pwd)
R=$S/results-fixed
mkdir -p "$R"
B=$HOME/explore/bench-apps
export EXCLUDE="claude --|codex app-server|opencode serve|/claude |/codex |claude-agent-sdk"
med() { tail -n 10 "$1" | cut -d, -f4 | sort -n | awk '{a[NR]=$1} END{printf "%.1f", a[int((NR+1)/2)]}'; }
sample() { "$S/sample-tree.sh" "$1" 20 3 "$2" > "$R/$1.csv"; echo "$1 median $(med "$R/$1.csv") MiB procs $(tail -1 "$R/$1.csv" | cut -d, -f3)"; }
wait_s() { perl -e "select(undef,undef,undef,$1)"; }

sample zeron-idle "Zeron.app/Contents/MacOS"

cd /Users/zainzafar/projects/fun/zenro
target/release/zenro serve --bind 127.0.0.1:7812 --data-dir "$B/zenro-data" --web-dir apps/web/dist --harness claude > "$B/zenro-server.log" 2>&1 &
(cd "$B/t3/t3-0.1.2-darwin-arm64" && ./t3 --mode web --port 7811 --host 127.0.0.1 --base-dir "$B/t3/home" --no-browser > "$B/t3/server.log" 2>&1 &)
wait_s 8
ZU=$(grep -o 'http://127.0.0.1:7812/#token=[A-Za-z0-9_-]*' "$B/zenro-server.log" | tail -1)
TP=$(cd "$B/t3/t3-0.1.2-darwin-arm64" && ./t3 pair --base-dir "$B/t3/home" 2>/dev/null | grep -o 'http://[^ ]*pair[^ ]*' | head -1)
echo "t3 pair link found: $([ -n "$TP" ] && echo yes || echo no)"

sample zenro-server "zenro serve --bind 127.0.0.1:7812"
sample t3-server "bench-apps/t3/home --no-browser"

open -na "Google Chrome" --args --user-data-dir="$B/chrome-blank" --no-first-run --no-default-browser-check --window-size=1440,900 "about:blank"
wait_s 20; sample chrome-blank "user-data-dir=$B/chrome-blank"; pkill -f "user-data-dir=$B/chrome-blank"; wait_s 3

open -na "Google Chrome" --args --user-data-dir="$B/chrome-zenro" --no-first-run --no-default-browser-check --window-size=1440,900 "$ZU"
wait_s 20; sample zenro-chrome "user-data-dir=$B/chrome-zenro"; pkill -f "user-data-dir=$B/chrome-zenro"; wait_s 3

if [ -n "$TP" ]; then
  open -na "Google Chrome" --args --user-data-dir="$B/chrome-t3" --no-first-run --no-default-browser-check --window-size=1440,900 "$TP"
  wait_s 20; sample t3-chrome "user-data-dir=$B/chrome-t3"; pkill -f "user-data-dir=$B/chrome-t3"; wait_s 3
fi

"$S/measure-webview.sh" webkit-blank "about:blank" 20 3 > "$R/webkit-blank.csv" 2>/dev/null
echo "webkit-blank median $(med "$R/webkit-blank.csv") MiB"; pkill -f "compare/webview-host"; wait_s 3
"$S/measure-webview.sh" webkit-zenro "$ZU" 20 3 > "$R/webkit-zenro.csv" 2>/dev/null
echo "webkit-zenro median $(med "$R/webkit-zenro.csv") MiB"; pkill -f "compare/webview-host"

pkill -f "zenro serve --bind 127.0.0.1:7812"
pkill -f "bench-apps/t3/home --no-browser"
echo done
