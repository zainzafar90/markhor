import type { PrCheck } from "../../contract/git/pull-request-checks-contract.ts";
import type { PrComment, PrThread } from "../../contract/git/pull-request-conversation-contract.ts";
import type { PrHeader } from "../../contract/git/pull-request-detail-contract.ts";

const PR_URL = "https://github.com/zain/site/pull/7";
export const HEAD = "a".repeat(40);

export function header(over: Partial<PrHeader> = {}): PrHeader {
  return {
    repo: "zain/site",
    number: 7,
    url: PR_URL,
    title: "Add the share sheet",
    body: "",
    body_cut: false,
    author: "zain",
    state: "open",
    head_branch: "markhor/share",
    base_branch: "main",
    head_sha: HEAD,
    review: null,
    mergeable: "clean",
    auto_merge: false,
    labels: [],
    reviewers: [],
    review_teams: [],
    additions: 1,
    deletions: 1,
    changed_files: 1,
    updated_at: "2026-10-26T08:00:00Z",
    reason: null,
    ...over,
  };
}

export function check(name: string, over: Partial<PrCheck> = {}): PrCheck {
  return {
    name,
    state: "failing",
    required: null,
    duration_ms: null,
    details_url: `https://github.com/zain/site/actions/runs/9`,
    rerunnable: true,
    ...over,
  };
}

export function comment(body: string, over: Partial<PrComment> = {}): PrComment {
  return {
    id: `c-${body.length}`,
    author: "reviewer",
    bot: false,
    body,
    body_cut: false,
    created_at: "2026-10-26T08:00:00Z",
    url: null,
    reactions: [],
    ...over,
  };
}

export function thread(id: string, comments: PrComment[], over: Partial<PrThread> = {}): PrThread {
  return {
    id,
    path: "src/share.ts",
    line: 12,
    start_line: null,
    side: "right",
    outdated: false,
    resolved: false,
    can_resolve: true,
    comments,
    comments_cut: { shown: comments.length, total: comments.length },
    ...over,
  };
}
