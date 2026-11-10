/* start..end is the text a pick replaces */
export type ComposerTrigger =
  | { kind: "slash"; query: string; start: number; end: number; atStart: boolean }
  | { kind: "mention"; query: string; start: number; end: number }
  | { kind: "skill"; query: string; start: number; end: number }
  | { kind: "pr"; query: string; start: number; end: number };

/* name characters only; "/usr/bin" never matches */
const SLASH_NAME = /^[\p{L}\p{N}_:.-]*$/u;
const MENTION_LOOKBACK = 256;

function isSpace(char: string | undefined): boolean {
  return char !== undefined && /\s/.test(char);
}

const FENCE_OPEN = /^ {0,3}(`{3,}|~{3,})/;

/* the open fence after this line, or null */
function fenceAfter(open: string | null, line: string): string | null {
  if (open === null) {
    return FENCE_OPEN.exec(line)?.[1] ?? null;
  }

  const bare = line.trim();
  const closes = bare.length >= open.length && bare === (open[0] ?? "").repeat(bare.length);

  return closes ? null : open;
}

/* span closes on equal-length backtick run */
function inlineOpen(line: string): boolean {
  let open = 0;

  for (const run of line.match(/`+/g) ?? []) {
    if (open === 0) {
      open = run.length;
    } else if (run.length === open) {
      open = 0;
    }
  }

  return open !== 0;
}

function inCode(text: string, caret: number): boolean {
  const lines = text.slice(0, caret).split("\n");
  const current = lines.pop() ?? "";
  let fence: string | null = null;

  for (const line of lines) {
    fence = fenceAfter(fence, line);
  }

  const now = fenceAfter(fence, current);

  if (now !== null) {
    return true;
  }

  return fence === null && inlineOpen(current);
}

function slashAt(text: string, caret: number): ComposerTrigger | null {
  let start = caret;

  while (start > 0 && !isSpace(text[start - 1])) {
    start -= 1;
  }

  if (text[start] !== "/") {
    return null;
  }

  const query = text.slice(start + 1, caret);

  if (!SLASH_NAME.test(query)) {
    return null;
  }

  const rest = /^\S*/.exec(text.slice(caret))?.[0] ?? "";

  /* "/usr|/bin": a later slash makes it a path */
  if (rest.includes("/")) {
    return null;
  }

  return {
    kind: "slash",
    query,
    start,
    end: caret + rest.length,
    atStart: text.slice(0, start).trim() === "",
  };
}

/* "a$b" and "$5.00" are not skills */
function skillAt(text: string, caret: number): ComposerTrigger | null {
  let start = caret;

  while (start > 0 && !isSpace(text[start - 1])) {
    start -= 1;
  }

  const query = text.slice(start + 1, caret);

  if (text[start] !== "$" || !SLASH_NAME.test(query) || /^\d/.test(query)) {
    return null;
  }

  const rest = /^[\p{L}\p{N}_:.-]*/u.exec(text.slice(caret))?.[0] ?? "";

  return { kind: "skill", query, start, end: caret + rest.length };
}

/* "C#" and "a#1" are not pull requests */
function prAt(text: string, caret: number): ComposerTrigger | null {
  let start = caret;

  while (start > 0 && !isSpace(text[start - 1])) {
    start -= 1;
  }

  const query = text.slice(start + 1, caret);

  if (text[start] !== "#" || !SLASH_NAME.test(query)) {
    return null;
  }

  const rest = /^[\p{L}\p{N}_:.-]*/u.exec(text.slice(caret))?.[0] ?? "";

  return { kind: "pr", query, start, end: caret + rest.length };
}

/* spaces allowed: paths may hold them */
function mentionAt(text: string, caret: number): ComposerTrigger | null {
  const lowest = Math.max(0, caret - MENTION_LOOKBACK);

  for (let at = caret - 1; at >= lowest; at -= 1) {
    const char = text[at];

    if (char === "\n") {
      return null;
    }

    if (char !== "@") {
      continue;
    }

    /* "(@src" counts; "me@host" does not */
    if (at > 0 && !isSpace(text[at - 1]) && !"([{>".includes(text[at - 1] ?? "")) {
      return null;
    }

    const quoted = text[at + 1] === '"';
    const query = text.slice(at + (quoted ? 2 : 1), caret);

    if (quoted && query.includes('"')) {
      return null;
    }

    if (!quoted && isSpace(query[0])) {
      return null;
    }

    /* pick replaces the whole token */
    const suffix = text.slice(caret);
    const rest = quoted
      ? (/^[^"\n]*(?:"|$)/.exec(suffix)?.[0] ?? "")
      : (/^[^\s@]*/.exec(suffix)?.[0] ?? "");

    return { kind: "mention", query, start: at, end: caret + rest.length };
  }

  return null;
}

/* null while composing: the IME owns the keys */
export function findTrigger(
  text: string,
  caret: number,
  composing: boolean,
): ComposerTrigger | null {
  if (composing || inCode(text, caret)) {
    return null;
  }

  return (
    slashAt(text, caret) ?? skillAt(text, caret) ?? prAt(text, caret) ?? mentionAt(text, caret)
  );
}
