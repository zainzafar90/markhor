import { readExact, readUuid } from "../contract-reader.ts";
import {
  DIFF_FILE_STATUSES,
  readPatch,
  type DiffFileStatus,
  type DiffPatch,
} from "./git-contract.ts";
import { PR_STATES, type PrState } from "./git-status-contract.ts";
import { readChecks, type PrChecks } from "./pull-request-checks-contract.ts";
import { readPrConversation, type PrConversation } from "./pull-request-conversation-contract.ts";
import {
  MERGEABLE_STATES,
  PR_REASONS,
  REVIEW_DECISIONS,
  readCut,
  readNames,
  readSection,
  type Mergeable,
  type PrCut,
  type PrReason,
  type PrSection,
  type ReviewDecision,
} from "./pull-request-facts-contract.ts";
import { readReviewTeams, type PrReviewTeam } from "./team/pull-request-team-contract.ts";

/* null means unknown, never zero */
export type PrHeader = {
  repo: string;
  number: number;
  url: string;
  title: string;
  body: string;
  body_cut: boolean;
  author: string;
  state: PrState;
  head_branch: string;
  base_branch: string;
  head_sha: string;
  review: ReviewDecision | null;
  mergeable: Mergeable;
  auto_merge: boolean;
  labels: string[];
  reviewers: string[];
  review_teams: PrReviewTeam[];
  additions: number | null;
  deletions: number | null;
  changed_files: number | null;
  updated_at: string;
  reason: PrReason | null;
};

export type PrFile = {
  path: string;
  old_path: string | null;
  status: DiffFileStatus;
  additions: number | null;
  deletions: number | null;
  binary: boolean;
  too_large: boolean;
};

export type PrFiles = { head_sha: string; files: PrFile[]; cut: PrCut };

/* sections fail alone; header is the read */
export type PrDetail = {
  environment_id: string;
  header: PrHeader;
  checks: PrSection<PrChecks>;
  conversation: PrSection<PrConversation>;
  files: PrSection<PrFiles>;
};

export type PrPatchReply = {
  environment_id: string;
  repo: string;
  number: number;
  head_sha: string;
  path: string;
  patch: DiffPatch;
};

function readHeader(value: unknown, path: string): PrHeader {
  const header = readExact(value, path, [
    "repo",
    "number",
    "url",
    "title",
    "body",
    "body_cut",
    "author",
    "state",
    "head_branch",
    "base_branch",
    "head_sha",
    "review",
    "mergeable",
    "auto_merge",
    "labels",
    "reviewers",
    "additions",
    "deletions",
    "changed_files",
    "updated_at",
    "reason",
  ]);

  return {
    repo: header.str("repo"),
    number: header.uint("number"),
    url: header.str("url"),
    title: header.str("title"),
    body: header.str("body"),
    body_cut: header.bool("body_cut"),
    author: header.str("author"),
    state: header.oneOf("state", PR_STATES),
    head_branch: header.str("head_branch"),
    base_branch: header.str("base_branch"),
    head_sha: header.str("head_sha"),
    review: header.nullableOneOf("review", REVIEW_DECISIONS),
    mergeable: header.oneOf("mergeable", MERGEABLE_STATES),
    auto_merge: header.bool("auto_merge"),
    labels: readNames(header, "labels"),
    reviewers: readNames(header, "reviewers"),
    review_teams: readReviewTeams(header.raw("review_teams"), "header.review_teams"),
    additions: header.nullableUint("additions"),
    deletions: header.nullableUint("deletions"),
    changed_files: header.nullableUint("changed_files"),
    updated_at: header.str("updated_at"),
    reason: header.nullableOneOf("reason", PR_REASONS),
  };
}

function readFile(value: unknown, path: string): PrFile {
  const file = readExact(value, path, [
    "path",
    "old_path",
    "status",
    "additions",
    "deletions",
    "binary",
    "too_large",
  ]);

  return {
    path: file.str("path"),
    old_path: file.nullableStr("old_path"),
    status: file.oneOf("status", DIFF_FILE_STATUSES),
    additions: file.nullableUint("additions"),
    deletions: file.nullableUint("deletions"),
    binary: file.bool("binary"),
    too_large: file.bool("too_large"),
  };
}

function readFiles(value: unknown, path: string): PrFiles {
  const files = readExact(value, path, ["head_sha", "files", "cut"]);

  return {
    head_sha: files.str("head_sha"),
    files: files.list("files").map((item, index) => readFile(item, `${path}.files[${index}]`)),
    cut: readCut(files.raw("cut"), `${path}.cut`),
  };
}

export function readPrDetail(value: unknown): PrDetail {
  const detail = readExact(value, "pr_detail", [
    "environment_id",
    "header",
    "checks",
    "conversation",
    "files",
  ]);

  return {
    environment_id: readUuid(detail, "environment_id"),
    header: readHeader(detail.raw("header"), "pr_detail.header"),
    checks: readSection(detail.raw("checks"), "pr_detail.checks", readChecks),
    conversation: readSection(
      detail.raw("conversation"),
      "pr_detail.conversation",
      readPrConversation,
    ),
    files: readSection(detail.raw("files"), "pr_detail.files", readFiles),
  };
}

export function readPrPatchReply(value: unknown): PrPatchReply {
  const reply = readExact(value, "pr_patch", [
    "environment_id",
    "repo",
    "number",
    "head_sha",
    "path",
    "patch",
  ]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    repo: reply.str("repo"),
    number: reply.uint("number"),
    head_sha: reply.str("head_sha"),
    path: reply.str("path"),
    patch: readPatch(reply.raw("patch"), "pr_patch.patch"),
  };
}
