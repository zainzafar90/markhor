#!/bin/bash
# write verbs of the fake gh, installed beside it as gh-write
# every call lands in writes.log; its stdin lands in stdin-<n>.txt
dir="${FAKE_GH_DIR:?}"

n=$(( $(wc -l < "$dir/writes.log" 2>/dev/null || echo 0) + 1 ))
printf '%s\n' "gh $*" >> "$dir/writes.log"
# an id lookup reads no stdin; the id is the path's last part
case "$*" in
  *"--jq .node_id"*) echo "NODE_${2##*/}"; exit 0 ;;
esac
# reads of the host-action writes answer from files the test saves
case "$*" in
  *"--jq .object.sha"*) cat "$dir/ref-sha.txt" 2>/dev/null || exit 1; exit 0 ;;
  *"--jq .head.repo.full_name"*) cat "$dir/head-repo.txt" 2>/dev/null || echo "fork/site"; exit 0 ;;
  *"default_branch"*) cat "$dir/pr-meta.txt" 2>/dev/null || exit 1; exit 0 ;;
  *"--jq .workflow_runs"*) cat "$dir/waiting-runs.txt" 2>/dev/null || exit 1; exit 0 ;;
esac
cat > "$dir/stdin-$n.txt"
cp "$dir/stdin-$n.txt" "$dir/last-stdin.txt"

if [ -f "$dir/write-latency" ]; then sleep "$(cat "$dir/write-latency")"; fi

case "$1 $2" in
  "pr comment") kind=comment ;;
  "pr edit") kind=edit ;;
  "pr ready") kind=ready ;;
  "pr close") kind=close ;;
  "pr reopen") kind=reopen ;;
  "pr merge") kind=merge ;;
  "run rerun") kind=rerun ;;
  "api graphql") kind=graphql ;;
  *)
    case "$*" in
      *"--method PATCH"*) kind=patch ;;
      *"--method PUT"*) kind=update ;;
      *"--method DELETE"*) kind=delete ;;
      *"/approve"*) kind=approve ;;
      *) kind=review ;;
    esac
    ;;
esac

for name in "fail-write-nth-$n" "fail-write-$kind" "fail-write"; do
  if [ -f "$dir/$name" ]; then
    cat "$dir/$name" >&2
    exit 1
  fi
done

# auto-merge flips what the next pr view reports
if [ "$kind" = merge ] && [ -f "$dir/view-$3.json" ]; then
  case "$*" in
    *"--disable-auto"*) to='null' ;;
    *) to='{"enabledAt":"2026-10-26T09:30:00Z"}' ;;
  esac
  sed "s/\"autoMergeRequest\":[^,]*,/\"autoMergeRequest\":$to,/" "$dir/view-$3.json" > "$dir/view-$3.tmp" && mv "$dir/view-$3.tmp" "$dir/view-$3.json"
fi

case "$kind" in
  comment) echo "https://github.com/zain/site/pull/12#issuecomment-1" ;;
  graphql|review|patch) echo '{"id":1}' ;;
esac
exit 0
