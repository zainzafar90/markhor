import type { RootId } from "../contract/workspace/folder-files-contract.ts";
import { fromFolder } from "./file-link-folder.ts";

export type FileRef = {
  /* absent or null: the chat folder */
  rootId?: RootId;
  path: string;
  line: number | null;
  endLine: number | null;
  column: number | null;
};

/* paths relative to root; folder anchors typed names */
export type FileIndex = { rootPrefix: string; paths: ReadonlySet<string>; folder?: string };

type ScanPart = { kind: "text"; text: string } | { kind: "ref"; text: string; ref: FileRef };

const HASH_POSITION = /^(.+?)#L(\d{1,7})(?:C(\d{1,7}))?(?:-L?(\d{1,7})(?:C\d{1,7})?)?$/;
const COLON_POSITION = /^(.+?):(\d{1,7})(?::(\d{1,7})|-(\d{1,7}))?$/;
const AFTER_QUOTE = String.raw`(:\d{1,7}(?::\d{1,7}|-\d{1,7})?)?`;
const TOKEN = new RegExp(
  String.raw`"([^"\n]{1,300})"${AFTER_QUOTE}|'([^'\n]{1,300})'${AFTER_QUOTE}|[^\s"'\x60]+`,
  "g",
);
const MAX_TOKEN = 1_024;
const OPENERS = "([{<";
const CLOSERS = ")]}>";
const TRAILING = ".,;:!?";

export function fileIndex(root: string, files: readonly string[]): FileIndex {
  return { rootPrefix: root.endsWith("/") ? root : `${root}/`, paths: new Set(files) };
}

/* 0 means no position */
function position(digits: string | undefined): number | null {
  const value = Number(digits);

  return digits === undefined || value === 0 ? null : value;
}

function unbalanced(text: string, closer: string): boolean {
  const opener = OPENERS[CLOSERS.indexOf(closer)];
  let balance = 0;

  for (const char of text) {
    if (char === opener) {
      balance += 1;
    } else if (char === closer) {
      balance -= 1;
    }
  }

  return balance < 0;
}

function trimmedSpan(token: string): { start: number; end: number } {
  let start = 0;
  let end = token.length;

  while (start < end && OPENERS.includes(token[start] ?? "")) {
    start += 1;
  }

  while (end > start) {
    const last = token[end - 1] ?? "";
    const closes = CLOSERS.includes(last) && unbalanced(token.slice(start, end), last);

    if (!closes && !TRAILING.includes(last)) {
      break;
    }

    end -= 1;
  }

  return { start, end };
}

/* a listed file, never through dot segments */
function listedPath(raw: string, index: FileIndex): string | null {
  let path = raw;

  if (path.startsWith(index.rootPrefix)) {
    path = path.slice(index.rootPrefix.length);
  } else {
    path = path.startsWith("./") ? path.slice(2) : path;

    if (index.folder) {
      const climbed = fromFolder(index.folder, path);

      if (climbed === null) {
        return null;
      }

      path = climbed;
    }
  }

  if (!index.paths.has(path)) {
    return null;
  }

  const plain = path.split("/").every((part) => part !== "" && part !== "." && part !== "..");

  return plain && !path.includes("\0") ? path : null;
}

function withPosition(text: string, index: FileIndex): FileRef | null {
  const plain = listedPath(text, index);

  if (plain !== null) {
    return { path: plain, line: null, endLine: null, column: null };
  }

  const hash = HASH_POSITION.exec(text);
  const found = hash ?? COLON_POSITION.exec(text);
  const path = found?.[1] === undefined ? null : listedPath(found[1], index);

  if (!found || path === null) {
    return null;
  }

  return {
    path,
    line: position(found[2]),
    endLine: position(found[4]),
    column: position(found[3]),
  };
}

export function resolveFileRef(raw: string, index: FileIndex): FileRef | null {
  const { start, end } = trimmedSpan(raw);

  return withPosition(raw.slice(start, end), index);
}

/* "path:line:col", the form people paste */
export function refLabel(ref: FileRef): string {
  if (ref.line === null) {
    return ref.path;
  }

  return `${ref.path}:${ref.line}${ref.column === null ? "" : `:${ref.column}`}`;
}

type Candidate = { start: number; end: number; ref: FileRef };

function candidateOf(match: RegExpExecArray, index: FileIndex): Candidate | null {
  const quoted = match[1] ?? match[3];

  if (quoted !== undefined) {
    const suffix = match[2] ?? match[4] ?? "";
    const ref = withPosition(`${quoted}${suffix}`, index);
    const end = match.index + (suffix === "" ? 1 + quoted.length : match[0].length);

    return ref && { start: match.index + 1, end, ref };
  }

  if (match[0].length > MAX_TOKEN) {
    return null;
  }

  const { start, end } = trimmedSpan(match[0]);
  const ref = withPosition(match[0].slice(start, end), index);

  return ref && { start: match.index + start, end: match.index + end, ref };
}

/* parts rejoin to the exact text */
export function scanFileRefs(text: string, index: FileIndex): ScanPart[] {
  const parts: ScanPart[] = [];
  let cursor = 0;

  TOKEN.lastIndex = 0;

  for (let match = TOKEN.exec(text); match !== null; match = TOKEN.exec(text)) {
    const found = candidateOf(match, index);

    if (found === null) {
      /* stray quote must not hide later paths */
      const quoted = match[1] !== undefined || match[3] !== undefined;

      TOKEN.lastIndex = quoted ? match.index + 1 : TOKEN.lastIndex;
      continue;
    }

    if (found.start > cursor) {
      parts.push({ kind: "text", text: text.slice(cursor, found.start) });
    }

    parts.push({ kind: "ref", text: text.slice(found.start, found.end), ref: found.ref });
    cursor = found.end;
  }

  if (cursor < text.length) {
    parts.push({ kind: "text", text: text.slice(cursor) });
  }

  return parts;
}
