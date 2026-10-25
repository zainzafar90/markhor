import { fail, readExact, readUuid } from "./contract-reader.ts";

export const FILE_SOURCES = ["git", "walk"] as const;

export type FileSource = (typeof FILE_SOURCES)[number];

/* paths relative to root, sorted */
export type FolderFiles = {
  environment_id: string;
  root: string;
  source: FileSource;
  files: string[];
  truncated: boolean;
};

/* size is the whole file; text may be cut */
export type FileText = {
  environment_id: string;
  path: string;
  size: number;
  text: string;
  truncated: boolean;
};

export function readFolderFiles(value: unknown): FolderFiles {
  const reply = readExact(value, "files", [
    "environment_id",
    "root",
    "source",
    "files",
    "truncated",
  ]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    root: reply.str("root"),
    source: reply.oneOf("source", FILE_SOURCES),
    files: reply
      .list("files")
      .map((item, index) =>
        typeof item === "string" ? item : fail(`files.files[${index}]`, "expected string"),
      ),
    truncated: reply.bool("truncated"),
  };
}

export function readFileText(value: unknown): FileText {
  const reply = readExact(value, "file", ["environment_id", "path", "size", "text", "truncated"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    path: reply.str("path"),
    size: reply.uint("size"),
    text: reply.str("text"),
    truncated: reply.bool("truncated"),
  };
}
