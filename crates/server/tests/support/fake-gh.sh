#!/bin/bash
# stands in for gh; state lives in $FAKE_GH_DIR
dir="${FAKE_GH_DIR:?}"
printf '%s\n' "gh $*" >> "$dir/calls.log"

if [ -f "$dir/latency" ]; then sleep "$(cat "$dir/latency")"; fi

# an inherited GH_REPO is recorded so tests can prove it never arrives
if [ -n "${GH_REPO:-}" ]; then printf '%s\n' "$GH_REPO" >> "$dir/inherited-gh-repo.log"; fi

# a push while the diff is read: once (push-on-diff-N) or on every read (flip-head-N "A B")
push_head() {
  if [ -f "$dir/push-on-diff-$1" ]; then mv "$dir/push-on-diff-$1" "$dir/view-$1.json"; fi
  if [ -f "$dir/flip-head-$1" ]; then
    read -r a b < "$dir/flip-head-$1"
    sed "s/$a/$b/" "$dir/view-$1.json" > "$dir/view-$1.tmp" && mv "$dir/view-$1.tmp" "$dir/view-$1.json"
    echo "$b $a" > "$dir/flip-head-$1"
  fi
}

# pull request reads: a rate limit or a named failure answers before any data
maybe_fail() {
  if [ -f "$dir/rate-limited" ]; then
    echo "GraphQL: API rate limit exceeded for user ID 1. (HTTP 403)" >&2
    exit 1
  fi
  if [ -f "$dir/fail-$1" ]; then
    cat "$dir/fail-$1" >&2
    exit 1
  fi
}

# writes go to the sibling script, which records their stdin
case "$*" in
  "pr merge"*"--auto"*|"pr merge"*"--disable-auto"*) exec "$(dirname "$0")/gh-write" "$@" ;;
esac
case "$1 $2" in
  "pr comment"|"pr edit"|"pr ready"|"pr close"|"pr reopen"|"run rerun")
    exec "$(dirname "$0")/gh-write" "$@"
    ;;
  "api repos/"*) exec "$(dirname "$0")/gh-write" "$@" ;;
esac
case "$*" in
  "api graphql"*"--input"*) exec "$(dirname "$0")/gh-write" "$@" ;;
esac

case "$1 $2" in
  "api orgs/"*)
    if [ -f "$dir/teams.json" ]; then cat "$dir/teams.json"; exit 0; fi
    cat "$dir/teams-error" >&2 2>/dev/null || echo "gh: Not Found (HTTP 404)" >&2
    exit 1
    ;;
  "api user")
    maybe_fail user
    cat "$dir/user" 2>/dev/null || echo zain
    exit 0
    ;;
  "api graphql")
    case "$*" in
      *reviewThreads*) kind=threads ;;
      *) kind=checks ;;
    esac
    maybe_fail "$kind"
    if [ -f "$dir/graphql-$kind.json" ]; then cat "$dir/graphql-$kind.json"; exit 0; fi
    echo "fake gh: no graphql-$kind.json" >&2
    exit 2
    ;;
  "api rate_limit")
    if [ -f "$dir/rate-limit.json" ]; then cat "$dir/rate-limit.json"; exit 0; fi
    exit 1
    ;;
  "pr diff")
    maybe_fail diff
    if [ -f "$dir/diff-$3.patch" ]; then cat "$dir/diff-$3.patch"; push_head "$3"; exit 0; fi
    echo "GraphQL: Could not resolve to a PullRequest with the number of $3. (repository.pullRequest)" >&2
    exit 1
    ;;
  "api --paginate")
    last="${!#}"
    number="${last#*/pulls/}"
    number="${number%%/*}"
    if [ -f "$dir/files-$number.ndjson" ]; then cat "$dir/files-$number.ndjson"; exit 0; fi
    echo "HTTP 404: Not Found" >&2
    exit 1
    ;;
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
    if [ -f "$dir/view-$3.json" ]; then
      maybe_fail view
      cat "$dir/view-$3.json"
      exit 0
    fi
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
    case "$*" in
      *--head*) ;;
      *)
        if [ -f "$dir/pr-list.json" ]; then
          maybe_fail list
          cat "$dir/pr-list.json"
          exit 0
        fi
        ;;
    esac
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
    # the merge lands, then every later read fails
    if [ -f "$dir/unreadable-after-merge" ]; then touch "$dir/view-fails"; fi
    if [ -f "$dir/queue-merge" ]; then exit 0; fi
    sed 's/"state":"OPEN"/"state":"MERGED"/' "$dir/pr.json" > "$dir/merged.json" || exit 1
    mv "$dir/merged.json" "$dir/pr.json" || exit 1
    exit 0
    ;;
  "repo view")
    case "$*" in
      *" -q "*) echo "zain/site"; exit 0 ;;
    esac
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
