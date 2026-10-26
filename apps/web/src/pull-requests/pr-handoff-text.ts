/* code points, so the formatter cannot inline invisible characters */
const HIDDEN: readonly (readonly [number, number])[] = [
  [0x00, 0x08],
  [0x0b, 0x1f],
  [0x7f, 0x9f],
  [0xad, 0xad],
  [0x61c, 0x61c],
  [0x180e, 0x180e],
  [0x200b, 0x200f],
  [0x202a, 0x202e],
  [0x2060, 0x206f],
  [0xfeff, 0xfeff],
  [0xe0000, 0xe007f],
];
const LINK = /https?:\/\/[^\s<>()[\]"'`]+/g;
const TRAILING = /[.,;:!?]+$/;

export const LINK_REMOVED = "[link removed]";

/* PR text is untrusted: no hidden, bidi or control characters */
export function sanitize(text: string): string {
  const plain = text.replaceAll(/\r\n?/g, "\n").replaceAll("\t", " ");

  return Array.from(plain)
    .filter((char) => !isHidden(char.codePointAt(0) ?? 0))
    .join("");
}

function isHidden(point: number): boolean {
  return HIDDEN.some(([from, to]) => point >= from && point <= to);
}

export function oneLine(text: string): string {
  return sanitize(text).replaceAll("\n", " ").trim();
}

/* every line starts with > so nothing reads as the hand-off's own text */
export function quoteLines(text: string): string {
  return sanitize(text)
    .split("\n")
    .map((line) => (line === "" ? ">" : `> ${line}`))
    .join("\n");
}

export type Clipped = { text: string; cut: boolean };

export function clipChars(text: string, max: number): Clipped {
  const points = Array.from(text);

  return points.length > max
    ? { text: points.slice(0, max).join(""), cut: true }
    : { text, cut: false };
}

function longestRun(text: string): number {
  return Math.max(0, ...Array.from(text.matchAll(/`+/g), (run) => run[0].length));
}

/* the fence is longer than any backtick run inside */
export function inlineCode(value: string): string {
  const clean = oneLine(value);

  if (clean === "") {
    return "(empty)";
  }

  const fence = "`".repeat(longestRun(clean) + 1);
  const pad = clean.startsWith("`") || clean.endsWith("`") ? " " : "";

  return `${fence}${pad}${clean}${pad}${fence}`;
}

function hostOf(url: string): string | null {
  try {
    return new URL(url).host;
  } catch {
    return null;
  }
}

/* exact host match; anything else is dropped */
export function keepOwnLinks(text: string, prUrl: string): string {
  const own = hostOf(prUrl);

  return text.replaceAll(LINK, (found) => {
    const trail = TRAILING.exec(found)?.[0] ?? "";
    const link = trail === "" ? found : found.slice(0, -trail.length);
    const host = hostOf(link);

    return own !== null && host === own ? found : `${LINK_REMOVED}${trail}`;
  });
}

/* a link from the PR's own host, or nothing */
export function ownLink(url: string | null, prUrl: string): string | null {
  if (url === null) {
    return null;
  }

  const clean = oneLine(url);

  return keepOwnLinks(clean, prUrl) === clean ? clean : null;
}
