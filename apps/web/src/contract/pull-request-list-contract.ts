import { CHECKS_SUMMARIES, type ChecksSummary } from "./git-status-contract.ts";
import { readExact, readUuid } from "./contract-reader.ts";
import {
  PR_GROUPS,
  PR_REASONS,
  REVIEW_DECISIONS,
  type PrGroup,
  type PrReason,
  type ReviewDecision,
} from "./pull-request-facts-contract.ts";

/* open PRs only; null means the host did not say */
export type PrListRow = {
  number: number;
  url: string;
  title: string;
  author: string;
  head_branch: string;
  base_branch: string;
  draft: boolean;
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
  };
}
