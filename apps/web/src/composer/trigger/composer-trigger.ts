/* start..end is the text a pick replaces */
export type ComposerTrigger =
  | { kind: "slash"; query: string; start: number; end: number; atStart: boolean }
  | { kind: "mention"; query: string; start: number; end: number };

/* name characters only: "/usr/bin" or a URL never match */
const SLASH_NAME = /^[\p{L}\p{N}_:.-]*$/u;
const MENTION_LOOKBACK = 256;

function isSpace(char: string | undefined): boolean {
  return char !== undefined && /\s/.test(char);
}

/* inside a ``` fence or an open `span` */
export function inCode(text: string, caret: number): boolean {
  const before = text.slice(0, caret);
  let fences = 0;

  for (let at = before.indexOf("```"); at !== -1; at = before.indexOf("```", at + 3)) {
    fences += 1;
  }

  if (fences % 2 === 1) {
    return true;
  }

  const line = before.slice(before.lastIndexOf("\n") + 1).replaceAll("```", "");

  return (line.split("`").length - 1) % 2 === 1;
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

    const query = text.slice(at + 1, caret);

    if (isSpace(query[0]) || isSpace(query.at(-1))) {
      return null;
    }

    return { kind: "mention", query, start: at, end: caret };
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

  return slashAt(text, caret) ?? mentionAt(text, caret);
}
