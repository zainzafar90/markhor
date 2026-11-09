import { fail, readExact, readTag, readUuid } from "../contract-reader.ts";

const FILE_SOURCES = ["git", "walk"] as const;

export type FileSource = (typeof FILE_SOURCES)[number];

/* null: chat folder; else reference folder id */
export type RootId = string | null;

/* paths relative to root, sorted */
export type FolderFiles = {
  environment_id: string;
  root: string;
  root_id: RootId;
  source: FileSource;
  files: string[];
  /* files that are symlinks */
  links: string[];
  /* reference roots: files with uncommitted changes */
  changed: string[];
  truncated: boolean;
};

const LINE_ENDINGS = ["lf", "crlf", "mixed", "none"] as const;

export type LineEnding = (typeof LINE_ENDINGS)[number];

/* a save sends this hash back */
export type FileExact = {
  /* SHA-256 of the raw bytes, lowercase hex */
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
  "git_folder",
] as const;

export type ReadOnlyReason = (typeof READ_ONLY_REASONS)[number];

export type FileEdit = { kind: "editable" } | { kind: "read_only"; reason: ReadOnlyReason };

export type FileWriter = { kind: "device"; name: string } | { kind: "other" };

/* null exact: bytes not vouched for */
export type FileText = {
  environment_id: string;
  root_id: RootId;
  path: string;
  size: number;
  text: string;
  truncated: boolean;
  exact: FileExact | null;
  edit: FileEdit;
  /* absent: never saved from here */
  last_writer?: FileWriter;
};

const SHA256_HEX = /^[0-9a-f]{64}$/;

export function readFileHash(value: string, path: string): string {
  return SHA256_HEX.test(value) ? value : fail(path, "expected a lowercase SHA-256");
}

function readNames(items: unknown[], path: string): string[] {
  return items.map((item, index) =>
    typeof item === "string" ? item : fail(`${path}[${index}]`, "expected string"),
  );
}

export function readFolderFiles(value: unknown): FolderFiles {
  const reply = readExact(
    value,
    "files",
    ["environment_id", "root", "root_id", "source", "files", "truncated"],
    ["links", "changed"],
  );

  return {
    environment_id: readUuid(reply, "environment_id"),
    root: reply.str("root"),
    root_id: reply.nullableStr("root_id"),
    source: reply.oneOf("source", FILE_SOURCES),
    files: readNames(reply.list("files"), "files.files"),
    links: reply.raw("links") === undefined ? [] : readNames(reply.list("links"), "files.links"),
    changed:
      reply.raw("changed") === undefined ? [] : readNames(reply.list("changed"), "files.changed"),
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

function readWriter(value: unknown): FileWriter {
  const kind = readTag(value, "file.last_writer", "kind");

  if (kind === "device") {
    return { kind, name: readExact(value, "file.last_writer", ["kind", "name"]).str("name") };
  }

  if (kind === "other") {
    readExact(value, "file.last_writer", ["kind"]);

    return { kind };
  }

  return fail("file.last_writer.kind", `unknown writer "${kind}"`);
}

export function readFileText(value: unknown): FileText {
  const reply = readExact(
    value,
    "file",
    ["environment_id", "root_id", "path", "size", "text", "truncated", "exact", "edit"],
    ["last_writer"],
  );
  const exact = readExactFacts(reply.raw("exact"), "file.exact");
  const edit = readEdit(reply.raw("edit"), "file.edit");

  const file: FileText = {
    environment_id: readUuid(reply, "environment_id"),
    root_id: reply.nullableStr("root_id"),
    path: reply.str("path"),
    size: reply.uint("size"),
    text: reply.str("text"),
    truncated: reply.bool("truncated"),
    exact,
    edit,
  };

  if (reply.raw("last_writer") !== undefined) {
    file.last_writer = readWriter(reply.raw("last_writer"));
  }

  return file.edit.kind === "editable" ? checkEditable(file) : file;
}

/* the edit cap; bigger files open read-only */
const MAX_EDIT_BYTES = 1024 * 1024;

/* editable only when bytes can round-trip */
function checkEditable(file: FileText): FileText {
  if (file.exact === null) {
    return fail("file.edit", "an editable file needs its exact facts");
  }

  if (file.truncated) {
    return fail("file.edit", "an editable file cannot be cut short");
  }

  if (file.exact.line_ending === "mixed") {
    return fail("file.edit", "an editable file cannot have mixed line endings");
  }

  if (file.root_id !== null) {
    return fail("file.edit", "a reference folder file cannot be editable");
  }

  if (file.size > MAX_EDIT_BYTES) {
    return fail("file.edit", "an editable file is at most 1 MiB");
  }

  return file;
}
