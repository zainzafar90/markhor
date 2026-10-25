export type JsoncResult = { kind: "ok"; value: unknown } | { kind: "invalid"; message: string };

/* index just past the closing quote */
function stringEnd(source: string, start: number): number {
  let at = start + 1;

  while (at < source.length) {
    const char = source[at];

    if (char === "\\") {
      at += 2;
      continue;
    }

    if (char === '"') {
      return at + 1;
    }

    at += 1;
  }

  return source.length;
}

function stripComments(source: string): string {
  const parts: string[] = [];
  let plainStart = 0;
  let at = 0;

  while (at < source.length) {
    const pair = source.slice(at, at + 2);

    if (source[at] === '"') {
      at = stringEnd(source, at);
      continue;
    }

    if (pair !== "//" && pair !== "/*") {
      at += 1;
      continue;
    }

    parts.push(source.slice(plainStart, at));

    const end = pair === "//" ? source.indexOf("\n", at) : source.indexOf("*/", at + 2);

    if (end === -1) {
      at = source.length;
    } else {
      at = pair === "//" ? end : end + 2;
    }

    parts.push(" ");
    plainStart = at;
  }

  parts.push(source.slice(plainStart));
  return parts.join("");
}

function closesNext(source: string, from: number): boolean {
  let at = from;

  while (at < source.length && /\s/.test(source[at] ?? "")) {
    at += 1;
  }

  return source[at] === "}" || source[at] === "]";
}

function stripTrailingCommas(source: string): string {
  const parts: string[] = [];
  let plainStart = 0;
  let at = 0;

  while (at < source.length) {
    if (source[at] === '"') {
      at = stringEnd(source, at);
      continue;
    }

    if (source[at] === "," && closesNext(source, at + 1)) {
      parts.push(source.slice(plainStart, at));
      plainStart = at + 1;
    }

    at += 1;
  }

  parts.push(source.slice(plainStart));
  return parts.join("");
}

/* VS Code theme files: comments and trailing commas allowed */
export function parseJsonc(source: string): JsoncResult {
  try {
    return { kind: "ok", value: JSON.parse(stripTrailingCommas(stripComments(source))) };
  } catch (error) {
    const message = error instanceof SyntaxError ? error.message : String(error);

    return { kind: "invalid", message: `Not valid JSON: ${message}` };
  }
}
