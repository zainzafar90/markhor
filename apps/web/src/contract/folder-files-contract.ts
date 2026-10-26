import { fail, readExact, readTag, readUuid } from "./contract-reader.ts";

export const FILE_SOURCES = ["git", "walk"] as const;

export type FileSource = (typeof FILE_SOURCES)[number];

/* null is the chat folder; else an opaque id of one of its project's reference folders */
export type RootId = string | null;

/* paths relative to root, sorted */
export type FolderFiles = {
  environment_id: string;
  root: string;
  root_id: RootId;
  source: FileSource;
  files: string[];
  truncated: boolean;
};

export const LINE_ENDINGS = ["lf", "crlf", "mixed", "none"] as const;

export type LineEnding = (typeof LINE_ENDINGS)[number];

/* facts about the exact bytes on disk; a save sends the hash back */
export type FileExact = {
  /* lowercase hex SHA-256 of every byte, never of the decoded text */
  hash: string;
  line_ending: LineEnding;
  bom: boolean;
};

export const READ_ONLY_REASONS = [
  "edits_disabled",
  "mixed_line_endings",
  "invalid_utf8",
  "binary",
  "too_large",
  "symlink",
  "hard_link",
  "reference_root",
] as const;

export type ReadOnlyReason = (typeof READ_ONLY_REASONS)[number];

export type FileEdit = { kind: "editable" } | { kind: "read_only"; reason: ReadOnlyReason };

/* size is the whole file; text may be cut; exact is null until the read can vouch for the bytes */
export type FileText = {
  environment_id: string;
  root_id: RootId;
  path: string;
  size: number;
  text: string;
  truncated: boolean;
  exact: FileExact | null;
  edit: FileEdit;
};

const SHA256_HEX = /^[0-9a-f]{64}$/;

export function readFileHash(value: string, path: string): string {
  return SHA256_HEX.test(value) ? value : fail(path, "expected a lowercase SHA-256");
}

export function readFolderFiles(value: unknown): FolderFiles {
  const reply = readExact(value, "files", [
    "environment_id",
    "root",
    "root_id",
    "source",
    "files",
    "truncated",
  ]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    root: reply.str("root"),
    root_id: reply.nullableStr("root_id"),
    source: reply.oneOf("source", FILE_SOURCES),
    files: reply
      .list("files")
      .map((item, index) =>
        typeof item === "string" ? item : fail(`files.files[${index}]`, "expected string"),
      ),
    truncated: reply.bool("truncated"),
  };
}

function readExactFacts(value: unknown, path: string): FileExact | null {
  if (value === null) {
    return null;
  }

  const exact = readExact(value, path, ["hash", "line_ending", "bom"]);

  return {
    hash: readFileHash(exact.str("hash"), `${path}.hash`),
    line_ending: exact.oneOf("line_ending", LINE_ENDINGS),
    bom: exact.bool("bom"),
  };
}

function readEdit(value: unknown, path: string): FileEdit {
  const kind = readTag(value, path, "kind");

  if (kind === "editable") {
    readExact(value, path, ["kind"]);

    return { kind };
  }

  if (kind === "read_only") {
    const edit = readExact(value, path, ["kind", "reason"]);

    return { kind, reason: edit.oneOf("reason", READ_ONLY_REASONS) };
  }

  return fail(`${path}.kind`, `unknown edit state "${kind}"`);
}

export function readFileText(value: unknown): FileText {
  const reply = readExact(value, "file", [
    "environment_id",
    "root_id",
    "path",
    "size",
    "text",
    "truncated",
    "exact",
    "edit",
  ]);
  const exact = readExactFacts(reply.raw("exact"), "file.exact");
  const edit = readEdit(reply.raw("edit"), "file.edit");

  if (edit.kind === "editable" && exact === null) {
    return fail("file.edit", "an editable file needs its exact facts");
  }

  return {
    environment_id: readUuid(reply, "environment_id"),
    root_id: reply.nullableStr("root_id"),
    path: reply.str("path"),
    size: reply.uint("size"),
    text: reply.str("text"),
    truncated: reply.bool("truncated"),
    exact,
    edit,
  };
}
