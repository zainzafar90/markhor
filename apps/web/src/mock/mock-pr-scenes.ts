import type { PrCheck, PrChecks } from "../contract/git/pull-request-checks-contract.ts";
import type { PrHeader } from "../contract/git/pull-request-detail-contract.ts";
import type { PrConversation } from "../contract/git/pull-request-conversation-contract.ts";
import type { PrListRow } from "../contract/git/pull-request-list-contract.ts";
import type { PrFailure, PrSection } from "../contract/git/pull-request-facts-contract.ts";
import { BIG_PR, BIG_TOTAL, filesOf } from "./mock-pr-files.ts";
import { busyConversation, quietConversation } from "./mock-pr-talk.ts";

export const REPO = "zain/markhor-site";
const AT = "2026-10-26T08:45:00Z";

/* matches the head the mock git status reports */
const DEFAULT_HEAD = "a".repeat(40);
export const BUSY = 12;
export const PENDING = 8;
const LOGGED_OUT = 9;
export const RATE_LIMITED = 13;
export const RATE_RESET = "2026-10-26T09:15:00Z";

export type Scene = {
  header: PrHeader;
  checks: PrChecks;
  conversation: PrSection<PrConversation>;
};

function check(name: string, state: PrCheck["state"]): PrCheck {
  return {
    name,
    state,
    required: name === "test" ? true : null,
    duration_ms: state === "pending" ? null : 91_000,
    details_url: `https://github.com/${REPO}/actions/runs/9001`,
    rerunnable: state === "failing",
  };
}

function summaryOf(checks: readonly PrCheck[]): PrChecks["summary"] {
  if (checks.some((each) => each.state === "failing")) {
    return "failing";
  }

  return checks.some((each) => each.state === "pending") ? "pending" : "passing";
}

function checksOf(head: string, states: [string, PrCheck["state"]][]): PrChecks {
  const checks = states.map(([name, state]) => check(name, state));
  return {
    head_sha: head,
    summary: summaryOf(checks),
    checks,
    cut: { shown: checks.length, total: checks.length },
  };
}

function header(number: number, over: Partial<PrHeader>): PrHeader {
  const files = filesOf(number);

  return {
    repo: REPO,
    number,
    url: `https://github.com/${REPO}/pull/${number}`,
    title: `Pull request ${number}`,
    body: "Adds a share sheet to the chat header.\n\n- opens from the menu\n- closes on Esc\n",
    body_cut: false,
    author: "zain",
    state: "open",
    head_branch: `markhor/${number}`,
    base_branch: "main",
    head_sha: DEFAULT_HEAD,
    review: null,
    mergeable: "unknown",
    auto_merge: false,
    labels: [],
    reviewers: [],
    review_teams: [{ slug: "zain/core", name: "Core crew" }],
    additions: 12,
    deletions: 3,
    changed_files: number === BIG_PR ? BIG_TOTAL : files.files.length,
    updated_at: AT,
    reason: null,
    ...over,
  };
}

const LOGGED_OUT_FAILURE: PrFailure = { class: "gh_logged_out", reset_at: null };

export function sceneOf(number: number, pendingPolls: number): Scene {
  const passing: [string, PrCheck["state"]][] = [
    ["test", "passing"],
    ["lint", "passing"],
  ];

  if (number === BUSY) {
    return {
      header: header(number, {
        title: "Add the share sheet",
        head_sha: "c".repeat(40),
        review: "changes_requested",
        mergeable: "clean",
        reason: "checks_failing",
      }),
      checks: checksOf("c".repeat(40), [
        ["test", "failing"],
        ["deploy", "pending"],
        ["lint", "passing"],
      ]),
      conversation: { state: "ready", data: busyConversation() },
    };
  }

  if (number === PENDING) {
    const state = pendingPolls >= 2 ? "passing" : "pending";

    return {
      header: header(number, { title: "Checks still running", head_sha: "d".repeat(40) }),
      checks: checksOf("d".repeat(40), [
        ["test", state],
        ["lint", "passing"],
      ]),
      conversation: { state: "ready", data: quietConversation() },
    };
  }

  return {
    header: header(number, {
      title: number === BIG_PR ? "Rework the whole layout" : `Pull request ${number}`,
      review: "approved",
      mergeable: "clean",
      reason: "ready_to_merge",
    }),
    checks: checksOf(DEFAULT_HEAD, passing),
    conversation:
      number === LOGGED_OUT
        ? { state: "failed", data: LOGGED_OUT_FAILURE }
        : { state: "ready", data: quietConversation() },
  };
}

function row(number: number, over: Partial<PrListRow>): PrListRow {
  return {
    number,
    url: `https://github.com/${REPO}/pull/${number}`,
    title: `Pull request ${number}`,
    author: "zain",
    head_branch: `markhor/${number}`,
    base_branch: "main",
    draft: false,
    state: "open",
    labels: [],
    checks: "passing",
    review: null,
    additions: 12,
    deletions: 3,
    updated_at: AT,
    group: "yours",
    reason: null,
    ...over,
  };
}

/* one page of rows; offset pages repeat nothing */
export function listRows(): PrListRow[] {
  return [
    row(BUSY, {
      title: "Add the share sheet",
      labels: ["bug", "design", "needs review"],
      checks: "failing",
      review: "changes_requested",
      group: "needs_you",
      reason: "checks_failing",
    }),
    row(PENDING, { title: "Checks still running", checks: "pending", labels: ["chore"] }),
    row(BIG_PR, { title: "Rework the whole layout", additions: 9000, deletions: 4000 }),
    row(LOGGED_OUT, {
      title: "Bump the lockfile",
      author: "dependabot",
      draft: true,
      state: "draft",
      labels: ["dependencies"],
      checks: null,
      review: null,
      additions: null,
      deletions: null,
      group: "others",
    }),
    row(RATE_LIMITED, { title: "Opens rate limited", author: "priya-k", group: "others" }),
    row(3, {
      title: "Fix a typo in the footer",
      author: "reviewer",
      labels: ["docs"],
      review: "approved",
      group: "others",
      reason: "ready_to_merge",
    }),
    row(4, { title: "Trim the changelog", author: "maya-dev", state: "merged", group: "others" }),
  ];
}
