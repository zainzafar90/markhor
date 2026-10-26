#!/bin/bash
# stands in for gh; state lives in $FAKE_GH_DIR
dir="${FAKE_GH_DIR:?}"
printf '%s\n' "gh $*" >> "$dir/calls.log"

case "$1 $2" in
  "auth status")
    if [ -f "$dir/auth-fails" ]; then
      echo "error connecting to api.github.com" >&2
      exit 1
    fi
    if [ -f "$dir/logged-out" ]; then
      echo "You are not logged into any GitHub hosts. To get started with GitHub CLI, please run:  gh auth login" >&2
      exit 1
    fi
    exit 0
    ;;
  "pr view")
    case "$3" in
      *[!0-9]*|"") ;;
      *)
        if [ -f "$dir/numbered-pr.json" ]; then
          cat "$dir/numbered-pr.json"
          exit 0
        fi
        ;;
    esac
    if [ -f "$dir/view-fails" ]; then
      echo "error connecting to api.github.com" >&2
      exit 1
    fi
    if [ -f "$dir/view-branch" ] && [ "$3" = "$(cat "$dir/view-branch")" ]; then
      cat "$dir/branch-pr.json"
      exit 0
    fi
    if [ -f "$dir/pr.json" ]; then
      cat "$dir/pr.json"
      exit 0
    fi
    echo "no pull requests found for branch \"$3\"" >&2
    exit 1
    ;;
  "pr list")
    state=""
    prev=""
    for arg in "$@"; do
      if [ "$prev" = "--state" ]; then state="$arg"; fi
      prev="$arg"
    done
    source="$dir/pr.json"
    if [ "$state" = "open" ] && [ -f "$dir/open-pr.json" ]; then source="$dir/open-pr.json"; fi
    if [ ! -f "$source" ]; then
      printf '[]'
      exit 0
    fi
    if [ "$state" = "open" ]; then
      case "$(cat "$source")" in
        *'"state":"OPEN"'*) ;;
        *) printf '[]'; exit 0 ;;
      esac
    fi
    printf '['
    cat "$source" || exit 1
    printf ']'
    exit 0
    ;;
  "pr create")
    body=""
    prev=""
    for arg in "$@"; do
      if [ "$prev" = "--body" ]; then body="$arg"; fi
      prev="$arg"
    done
    printf '%s' "$body" > "$dir/last-body.txt"
    head=$(git rev-parse HEAD) || exit 1
    branch=$(git branch --show-current) || exit 1
    printf '{"number":7,"url":"https://github.com/zain/site/pull/7","state":"OPEN","isDraft":false,"headRefOid":"%s","headRefName":"%s","statusCheckRollup":[]}' "$head" "$branch" > "$dir/pr.json"
    echo "https://github.com/zain/site/pull/7"
    exit 0
    ;;
  "pr merge")
    prev=""
    for arg in "$@"; do
      if [ "$prev" = "--match-head-commit" ] && [ -f "$dir/advanced-head" ] && [ "$arg" != "$(cat "$dir/advanced-head")" ]; then
        echo "pull request head changed; refusing merge" >&2
        exit 1
      fi
      prev="$arg"
    done
    sed 's/"state":"OPEN"/"state":"MERGED"/' "$dir/pr.json" > "$dir/merged.json" || exit 1
    mv "$dir/merged.json" "$dir/pr.json" || exit 1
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
