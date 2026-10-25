#!/usr/bin/env bash
# usage: measure-webview.sh <label> <url> <samples> <interval_s>
# Launches the WebKit test window, finds the WebKit helper processes it
# spawned (new since launch), and samples their physical footprint plus
# the host's. Prints CSV; leaves the window open (pid on stderr).
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
label=$1; url=$2; samples=$3; every=$4
before=$( (pgrep -f "com.apple.WebKit" || true) | sort -n | tr '\n' ' ')
"$here/webview-host" "$url" >/dev/null 2>&1 &
host=$!
echo "host pid $host" >&2
perl -e 'select(undef,undef,undef,8)'
mine=$( (pgrep -f "com.apple.WebKit" || true) | sort -n | awk -v b=" $before " 'index(b, " " $1 " ") == 0' | tr '\n' ' ')
echo "webkit helpers: $(for p in $mine; do ps -o comm= -p "$p" | sed 's#.*/##'; done | sort | uniq -c | tr -s ' ' | tr '\n' ';')" >&2
echo "label,t,procs,footprint_mib,cpu_pct"
for ((t = 0; t < samples; t++)); do
  pids="$host $mine"
  args=$(for p in $pids; do printf ' -p %s' "$p"; done)
  fp=$(footprint --noCategories -f bytes $args 2>/dev/null | awk '
    /Footprint:/ && !/^Summary/ { for (i = 1; i <= NF; i++) if ($i == "Footprint:") { s += $(i + 1); break } }
    END { printf "%.1f", s / 1048576 }')
  cpu=$(ps -o %cpu= -p "$(echo $pids | tr ' ' ',')" 2>/dev/null | awk '{ s += $1 } END { printf "%.1f", s }')
  n=$(echo $pids | wc -w | tr -d ' ')
  echo "$label,$((t * every)),$n,$fp,$cpu"
  sleep "$every"
done
