import { fail, readExact, readOptionalStr, readTag, readUuid } from "./contract-reader.ts";

export const DIFF_FILE_STATUSES = ["added", "modified", "deleted", "renamed"] as const;

export type DiffFileStatus = (typeof DIFF_FILE_STATUSES)[number];

export type DiffPatch =
  | { kind: "text"; text: string }
  | { kind: "binary" }
  | { kind: "too_large"; bytes: number };

/* counts are null for binary files */
export type DiffFile = {
  path: string;
  old_path: string | null;
  status: DiffFileStatus;
  additions: number | null;
  deletions: number | null;
  patch: DiffPatch;
};

export type DiffReply = {
  environment_id: string;
  conversation_id: string;
  branch: string | null;
  base_branch: string;
  base_commit: string;
  has_remote: boolean;
  files: DiffFile[];
  truncated: boolean;
};

/* confirmed answers a confirm_required */
export type PublishBody = { message: string | null; confirmed?: boolean };

export type PublishReply = {
  environment_id: string;
  conversation_id: string;
  worktree_id: string;
  branch: string;
  commit: string;
  pr_url: string | null;
  pr_number: number | null;
  published_repo_url: string | null;
};

export function readPatch(value: unknown, path: string): DiffPatch {
  const kind = readTag(value, path, "kind");

  switch (kind) {
    case "text": {
      return { kind, text: readExact(value, path, ["kind", "text"]).str("text") };
    }
    case "binary": {
      readExact(value, path, ["kind"]);
      return { kind };
    }
    case "too_large": {
      return { kind, bytes: readExact(value, path, ["kind", "bytes"]).uint("bytes") };
    }
    default: {
      return fail(`${path}.kind`, `unknown patch kind "${kind}"`);
    }
  }
}

export function readDiffFile(value: unknown, path: string): DiffFile {
  const file = readExact(value, path, [
    "path",
    "old_path",
    "status",
    "additions",
    "deletions",
    "patch",
  ]);

  return {
    path: file.str("path"),
    old_path: file.nullableStr("old_path"),
    status: file.oneOf("status", DIFF_FILE_STATUSES),
    additions: file.nullableUint("additions"),
    deletions: file.nullableUint("deletions"),
    patch: readPatch(file.raw("patch"), `${path}.patch`),
  };
}

export function readDiffReply(value: unknown): DiffReply {
  const diff = readExact(value, "diff", [
    "environment_id",
    "conversation_id",
    "branch",
    "base_branch",
    "base_commit",
    "has_remote",
    "files",
    "truncated",
  ]);

  return {
    environment_id: readUuid(diff, "environment_id"),
    conversation_id: readUuid(diff, "conversation_id"),
    branch: diff.nullableStr("branch"),
    base_branch: diff.str("base_branch"),
    base_commit: diff.str("base_commit"),
    has_remote: diff.bool("has_remote"),
    files: diff.list("files").map((item, index) => readDiffFile(item, `diff.files[${index}]`)),
    truncated: diff.bool("truncated"),
  };
}

export function readPublishBody(value: unknown): PublishBody {
  const body = readExact(value, "publish", [], ["message", "confirmed"]);

  return {
    message: readOptionalStr(body, "message"),
    confirmed: body.raw("confirmed") === undefined ? false : body.bool("confirmed"),
  };
}

export function readPublishReply(value: unknown): PublishReply {
  const reply = readExact(value, "published", [
    "environment_id",
    "conversation_id",
    "worktree_id",
    "branch",
    "commit",
    "pr_url",
    "pr_number",
    "published_repo_url",
  ]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    conversation_id: readUuid(reply, "conversation_id"),
    worktree_id: readUuid(reply, "worktree_id"),
    branch: reply.str("branch"),
    commit: reply.str("commit"),
    pr_url: reply.nullableStr("pr_url"),
    pr_number: reply.nullableUint("pr_number"),
    published_repo_url: reply.nullableStr("published_repo_url"),
  };
}
