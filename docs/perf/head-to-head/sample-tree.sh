#!/usr/bin/env bash
# usage: sample-tree.sh <label> <samples> <interval_s> '<pattern>|<pattern>...'
# Each sample: every process whose command contains a pattern, plus descendants.
# Reports process count, macOS physical footprint (what Activity Monitor calls
# Memory, MiB), RSS (MiB) and CPU%. Writes CSV to stdout.
set -euo pipefail
label=$1; samples=$2; every=$3; pats=$4
echo "label,t,procs,footprint_mib,rss_mib,cpu_pct"
for ((t = 0; t < samples; t++)); do
  tree=$(ps -axo pid=,ppid=,rss=,%cpu=,command= | awk -v pats="$pats" -v xpats="${EXCLUDE:-}" '
    BEGIN { n = split(pats, p, "|"); xn = split(xpats, x, "|") }
    {
      pid[NR] = $1; ppid[NR] = $2; rss[NR] = $3; cpu[NR] = $4
      if ($0 ~ /sample-tree|footprint/) next
      if ($5 ~ /(^|\/)(zsh|bash|sh)$/ && $6 == "-c") next
      for (i = 1; i <= xn; i++) if (x[i] != "" && index($0, x[i])) { agent[$1] = 1; next }
      for (i = 1; i <= n; i++) if (p[i] != "" && index($0, p[i])) { keep[$1] = 1; break }
    }
    END {
      changed = 1
      while (changed) { changed = 0
        for (i = 1; i <= NR; i++) if (!(pid[i] in keep) && (ppid[i] in keep)) { keep[pid[i]] = 1; changed = 1 } }
      for (i = 1; i <= NR; i++) if ((pid[i] in keep) && (pid[i] in agent)) drop[pid[i]] = 1
      changed = 1
      while (changed) { changed = 0
        for (i = 1; i <= NR; i++) if ((pid[i] in keep) && !(pid[i] in drop) && (ppid[i] in drop)) { drop[pid[i]] = 1; changed = 1 } }
      for (i = 1; i <= NR; i++) if ((pid[i] in keep) && !(pid[i] in drop)) printf "%s %s %s\n", pid[i], rss[i], cpu[i]
    }')
  if [ -z "$tree" ]; then
    echo "$label,$((t * every)),0,0,0,0"
  else
    args=$(printf '%s\n' "$tree" | awk '{ printf " -p %s", $1 }')
    fp=$(footprint --noCategories -f bytes $args 2>/dev/null | awk '
      /Footprint:/ && !/^Summary/ { for (i = 1; i <= NF; i++) if ($i == "Footprint:") { s += $(i + 1); break } }
      END { printf "%.1f", s / 1048576 }')
    printf '%s\n' "$tree" | awk -v label="$label" -v t="$((t * every))" -v fp="$fp" '
      { c++; m += $2; u += $3 }
      END { printf "%s,%d,%d,%s,%.1f,%.1f\n", label, t, c, fp, m / 1024, u }'
  fi
  sleep "$every"
done
