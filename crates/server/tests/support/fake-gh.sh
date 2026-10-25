#!/bin/bash
# stands in for gh; state lives in $FAKE_GH_DIR
dir="${FAKE_GH_DIR:?}"
printf '%s\n' "gh $*" >> "$dir/calls.log"

case "$1 $2" in
  "auth status")
    if [ -f "$dir/logged-out" ]; then
      echo "You are not logged into any GitHub hosts. To get started with GitHub CLI, please run:  gh auth login" >&2
      exit 1
    fi
    exit 0
    ;;
  "pr view")
    if [ -f "$dir/view-fails" ]; then
      echo "error connecting to api.github.com" >&2
      exit 1
    fi
    if [ -f "$dir/pr.json" ]; then
      cat "$dir/pr.json"
      exit 0
    fi
    echo "no pull requests found for branch \"$3\"" >&2
    exit 1
    ;;
  "pr create")
    body=""
    prev=""
    for arg in "$@"; do
      if [ "$prev" = "--body" ]; then body="$arg"; fi
      prev="$arg"
    done
    printf '%s' "$body" > "$dir/last-body.txt"
    printf '%s' '{"number":7,"url":"https://github.com/zain/site/pull/7","state":"OPEN","isDraft":false,"statusCheckRollup":[]}' > "$dir/pr.json"
    echo "https://github.com/zain/site/pull/7"
    exit 0
    ;;
  "pr merge")
    printf '%s' '{"number":7,"url":"https://github.com/zain/site/pull/7","state":"MERGED","isDraft":false,"statusCheckRollup":[]}' > "$dir/pr.json"
    exit 0
    ;;
  "repo view")
    if [ -f "$dir/repo.json" ]; then
      cat "$dir/repo.json"
      exit 0
    fi
    echo '{"nameWithOwner":"zain/site","mergeCommitAllowed":false,"squashMergeAllowed":true,"rebaseMergeAllowed":true}'
    exit 0
    ;;
esac

echo "fake gh: unsupported $*" >&2
exit 2
