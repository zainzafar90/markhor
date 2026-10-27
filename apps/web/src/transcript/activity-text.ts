import { withoutSecrets } from "../errors/error-secrets.ts";

export const MAX_LABEL = 120;

/* more than the label shows, so a cut never splits a secret in view */
const MASK_WINDOW = 400;

const MAX_THOUGHT_LINE = 200;
const SCAN_WINDOW = 4_096;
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
const CONTEXT = 512;
const OPEN_VALUE = /[:=]\s*$/;

/* a cut can start inside a value, so the first line is unreadable */
function afterPartialLine(text: string): string {
  let rest = text;
  let dropped = "";

  do {
    const lineEnd = rest.indexOf("\n");

    if (lineEnd === -1) {
      return "";
    }

    dropped = rest.slice(0, lineEnd);
    rest = rest.slice(lineEnd + 1);
  } while (OPEN_VALUE.test(dropped) || dropped.trim().length === 0);

  return rest;
}

let lastMasked: { text: string; tail: string } | null = null;

/* secrets are masked before any cut, across line breaks */
function maskedTail(text: string): string {
  if (lastMasked?.text === text) {
    return lastMasked.tail;
  }

  const cutRaw = text.length > SCAN_WINDOW + CONTEXT;
  const masked = withoutSecrets(cutRaw ? text.slice(-(SCAN_WINDOW + CONTEXT)) : text);
  const tail = masked.length > SCAN_WINDOW ? masked.slice(-SCAN_WINDOW) : masked;
  const readable = cutRaw ? afterPartialLine(tail) : tail;

  lastMasked = { text, tail: readable };

  return readable;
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
  const flat = plain(heading ?? lastParagraph(tail))
    .replace(/\s+/g, " ")
    .trim();

  if (heading !== null) {
    return clampLabel(flat);
  }

  const sentence = SENTENCE.exec(flat)?.[1] ?? flat;

  return sentence.length > 0 ? clampLabel(sentence) : null;
}

/* the last non-blank lines of a thought */
export function thoughtTail(text: string, lines: number): string[] {
  return maskedTail(text)
    .split("\n")
    .map((line) => plain(line).trim())
    .filter((line) => line.length > 0)
    .slice(-lines)
    .map((line) => cut(line, MAX_THOUGHT_LINE));
}
