import { scanFileRefs, type FileIndex, type FileRef } from "../file-links/file-link-scan.ts";

export type TerminalLink =
  | { kind: "url"; start: number; end: number; text: string }
  | { kind: "file"; start: number; end: number; text: string; ref: FileRef };

const URL_PATTERN = /https?:\/\/[^\s<>"'`]+/g;
const TRAILING = /[.,;:!?)\]}]+$/;
const LOOPBACK = new Set(["localhost", "127.0.0.1", "[::1]", "0.0.0.0"]);

export function classifyUrl(url: string): "loopback" | "external" {
  try {
    const { hostname } = new URL(url);

    return LOOPBACK.has(hostname) || hostname.startsWith("127.") ? "loopback" : "external";
  } catch {
    return "external";
  }
}

function urlLinks(line: string): TerminalLink[] {
  const links: TerminalLink[] = [];

  for (const match of line.matchAll(URL_PATTERN)) {
    const text = match[0].replace(TRAILING, "");

    links.push({ kind: "url", start: match.index, end: match.index + text.length, text });
  }

  return links;
}

function fileLinks(line: string, index: FileIndex): TerminalLink[] {
  const links: TerminalLink[] = [];
  let cursor = 0;

  for (const part of scanFileRefs(line, index)) {
    if (part.kind === "ref") {
      links.push({
        kind: "file",
        start: cursor,
        end: cursor + part.text.length,
        text: part.text,
        ref: part.ref,
      });
    }

    cursor += part.text.length;
  }

  return links;
}

function overlaps(link: TerminalLink, others: readonly TerminalLink[]): boolean {
  return others.some((other) => link.start < other.end && other.start < link.end);
}

/* a url wins over a path found inside it */
export function detectLinks(line: string, index: FileIndex | null): TerminalLink[] {
  const urls = urlLinks(line);
  const files = index === null ? [] : fileLinks(line, index).filter((one) => !overlaps(one, urls));

  return [...urls, ...files].toSorted((a, b) => a.start - b.start);
}
