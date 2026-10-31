import { withoutSecrets } from "../../errors/error-secrets.ts";

export const MAX_LABEL = 120;

/* more than the label shows, so a cut never splits a secret in view */
const MASK_WINDOW = 400;

const MAX_THOUGHT_LINE = 200;
const SCAN_WINDOW = 1_024;
const HEADING = /^\s*\*\*(.+?)\*\*\s*:?\s*$/;
const SENTENCE = /^(.+?[.!?]["'”’)]?)(?:\s|$)/s;
const LINK = /!?\[([^\]]*)\]\([^)]*\)/g;
const LIST_MARK = /^[ \t]*(?:#{1,6}|[-*+]|\d+\.)[ \t]+/gm;
const MARKS = /`+|\*\*|~~/g;
const PARAGRAPH_BREAK = /\n\s*\n/;
const fieldPatterns = new Map<string, RegExp>();

function cut(text: string, max: number): string {
  return text.length > max ? `${text.slice(0, max - 1)}…` : text;
}

/* one line, secrets masked, at most 120 characters */
export function clampLabel(text: string): string {
  const flat = text.replace(/\s+/g, " ").trim().slice(0, MASK_WINDOW);

  return cut(withoutSecrets(flat), MAX_LABEL);
}

function plain(markdown: string): string {
  return markdown.replace(LINK, "$1").replace(LIST_MARK, "").replace(MARKS, "");
}

function fieldPattern(key: string): RegExp {
  const known = fieldPatterns.get(key);

  if (known) {
    return known;
  }

  const pattern = new RegExp(`"${key}"\\s*:\\s*"((?:[^"\\\\]|\\\\.)*)`);

  fieldPatterns.set(key, pattern);

  return pattern;
}

function decode(raw: string): string {
  try {
    const decoded: unknown = JSON.parse(`"${raw}"`);

    return typeof decoded === "string" ? decoded : raw;
  } catch {
    /* a preview cut inside an escape */
    return raw;
  }
}

/* reads a string field from a JSON-ish preview that may be cut short */
export function previewField(preview: string, keys: readonly string[]): string | null {
  for (const key of keys) {
    const raw = fieldPattern(key).exec(preview)?.[1];

    if (raw !== undefined && raw.length > 0) {
      return decode(raw);
    }
  }

  return null;
}

/* the file name and two folders above it */
export function shortPath(path: string): string {
  const parts = path.split("/").filter((part) => part.length > 0);

  return parts.length > 3 ? `…/${parts.slice(-3).join("/")}` : path;
}

/* a key just before the cut still masks the value after it */
const CONTEXT = 256;
const OPEN_VALUE = /[:=]\s*$/;

const LINE_HEAD = /^[^\n]*\n/;
const WORD_HEAD = /^\S*\s+/;

/* a cut can start inside a value, so its first line or word is unreadable */
function afterPartial(text: string): string {
  const head = text.includes("\n") ? LINE_HEAD : WORD_HEAD;
  let rest = text;
  let dropped = "";

  do {
    const next = head.exec(rest)?.[0];

    if (next === undefined) {
      return "";
    }

    dropped = next;
    rest = rest.slice(next.length);
  } while (OPEN_VALUE.test(dropped) || dropped.trim().length === 0);

  return rest;
}

/* values end with their line, so a line's key must be in view */
const LINE_CAP = 3_072;

function maskStart(text: string): { start: number; whole: boolean } {
  const cutAt = text.length - (SCAN_WINDOW + CONTEXT);

  if (cutAt <= 0) {
    return { start: 0, whole: true };
  }

  const base = Math.max(0, cutAt - LINE_CAP);
  const found = text.slice(base, cutAt).lastIndexOf("\n");

  if (found === -1 && base > 0) {
    return { start: cutAt, whole: false };
  }

  const lineStart = found === -1 ? 0 : base + found + 1;

  return { start: Math.max(0, lineStart - CONTEXT), whole: true };
}

/* secrets are masked before any cut, across line breaks */
function maskedTail(text: string): string {
  const { start, whole } = maskStart(text);

  if (!whole && !text.slice(start).includes("\n")) {
    const lineStart = text.lastIndexOf("\n", start - 1) + 1;
    const context = Math.max(0, lineStart - CONTEXT);
    const boundary = context === 0 ? 0 : text.indexOf("\n", context) + 1;
    const prefix = text.slice(boundary, lineStart + SCAN_WINDOW + CONTEXT);

    return withoutSecrets(prefix).slice(0, SCAN_WINDOW);
  }

  const masked = withoutSecrets(start > 0 ? text.slice(start) : text);
  const tail = masked.length > SCAN_WINDOW ? masked.slice(-SCAN_WINDOW) : masked;
  const unsafe = start > 0 && (!whole || masked.length <= SCAN_WINDOW);

  return unsafe ? afterPartial(tail) : tail;
}

function lastHeading(lines: readonly string[]): string | null {
  for (let at = lines.length - 1; at >= 0; at -= 1) {
    const heading = HEADING.exec(lines[at] ?? "")?.[1];

    if (heading) {
      return heading;
    }
  }

  return null;
}

function lastParagraph(tail: string): string {
  const paragraphs = tail.split(PARAGRAPH_BREAK).filter((part) => part.trim().length > 0);

  return paragraphs.at(-1)?.trim() ?? "";
}

/* last heading, else the first sentence of the last paragraph */
export function thoughtLine(text: string): string | null {
  const tail = maskedTail(text);
  const heading = lastHeading(tail.split("\n"));
  const flat = withoutSecrets(
    plain(heading ?? lastParagraph(tail))
      .replace(/\s+/g, " ")
      .trim(),
  );

  if (heading !== null) {
    return clampLabel(flat);
  }

  const sentence = SENTENCE.exec(flat)?.[1] ?? flat;

  return sentence.length > 0 ? clampLabel(sentence) : null;
}

/* the last non-blank lines of a thought, masked again once plain */
export function thoughtTail(text: string, lines: number): string[] {
  const shown = maskedTail(text)
    .split("\n")
    .map((line) => plain(line).trim().slice(0, MASK_WINDOW))
    .filter((line) => line.length > 0)
    .slice(-lines);

  return withoutSecrets(shown.join("\n"))
    .split("\n")
    .map((line) => cut(line, MAX_THOUGHT_LINE));
}
