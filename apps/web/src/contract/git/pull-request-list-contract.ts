import {
  CHECKS_SUMMARIES,
  PR_STATES,
  type ChecksSummary,
  type PrState,
} from "./git-status-contract.ts";
import { readExact, readUuid } from "../contract-reader.ts";
import {
  PR_GROUPS,
  PR_REASONS,
  REVIEW_DECISIONS,
  readNames,
  type PrGroup,
  type PrReason,
  type ReviewDecision,
} from "./pull-request-facts-contract.ts";
import { readPrStacks, type PrStack } from "./stack/pull-request-stack-contract.ts";

/* null means unknown */
export type PrListRow = {
  number: number;
  url: string;
  title: string;
  author: string;
  head_branch: string;
  base_branch: string;
  draft: boolean;
  state: PrState;
  labels: string[];
  checks: ChecksSummary | null;
  review: ReviewDecision | null;
  additions: number | null;
  deletions: number | null;
  updated_at: string;
  group: PrGroup;
  reason: PrReason | null;
};

export type PrList = {
  environment_id: string;
  project_id: string;
  repo: string;
  rows: PrListRow[];
  next_cursor: string | null;
  stacks: PrStack[];
};

function readRow(value: unknown, path: string): PrListRow {
  const row = readExact(value, path, [
    "number",
    "url",
    "title",
    "author",
    "head_branch",
    "base_branch",
    "draft",
    "state",
    "labels",
    "checks",
    "review",
    "additions",
    "deletions",
    "updated_at",
    "group",
    "reason",
  ]);

  return {
    number: row.uint("number"),
    url: row.str("url"),
    title: row.str("title"),
    author: row.str("author"),
    head_branch: row.str("head_branch"),
    base_branch: row.str("base_branch"),
    draft: row.bool("draft"),
    state: row.oneOf("state", PR_STATES),
    labels: readNames(row, "labels"),
    checks: row.nullableOneOf("checks", CHECKS_SUMMARIES),
    review: row.nullableOneOf("review", REVIEW_DECISIONS),
    additions: row.nullableUint("additions"),
    deletions: row.nullableUint("deletions"),
    updated_at: row.str("updated_at"),
    group: row.oneOf("group", PR_GROUPS),
    reason: row.nullableOneOf("reason", PR_REASONS),
  };
}

export function readPrList(value: unknown): PrList {
  const list = readExact(value, "pr_list", [
    "environment_id",
    "project_id",
    "repo",
    "rows",
    "next_cursor",
  ]);

  return {
    environment_id: readUuid(list, "environment_id"),
    project_id: readUuid(list, "project_id"),
    repo: list.str("repo"),
    rows: list.list("rows").map((row, index) => readRow(row, `pr_list.rows[${index}]`)),
    next_cursor: list.nullableStr("next_cursor"),
    stacks: readPrStacks(list.raw("stacks"), "pr_list.stacks"),
  };
}

export const PR_LIST_STATES = ["open", "closed", "merged"] as const;

export type PrListState = (typeof PR_LIST_STATES)[number];

export type PrListFilter = {
  state: PrListState;
  mine: boolean;
  review_requested: boolean;
  draft: boolean;
  label: string | null;
};

export const NO_PR_FILTER: PrListFilter = {
  state: "open",
  mine: false,
  review_requested: false,
  draft: false,
  label: null,
};
