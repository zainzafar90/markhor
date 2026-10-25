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

function scanTail(text: string): string {
  return text.length > SCAN_WINDOW ? text.slice(-SCAN_WINDOW) : text;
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
  const tail = scanTail(text);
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
  return scanTail(text)
    .split("\n")
    .map((line) => plain(line).trim())
    .filter((line) => line.length > 0)
    .slice(-lines)
    .map((line) => cut(withoutSecrets(line.slice(0, MASK_WINDOW)), MAX_THOUGHT_LINE));
}
