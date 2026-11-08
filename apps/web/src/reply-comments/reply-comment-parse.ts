import {
  HEADER,
  INDENT,
  LABEL_SHAPE,
  TERMINAL_HEADER,
  TERMINAL_SHAPE,
  type CommentSource,
  type ReplyComment,
  type TerminalSource,
} from "./reply-comment-format.ts";

type ParsedComments = { body: string; items: ReplyComment[] };

function unquote(line: string): string {
  return line.startsWith("> ") ? line.slice(2) : line.slice(1);
}

function unescape(line: string): string {
  return /^\\[>\\]/.test(line) ? line.slice(1) : line;
}

function parseSource(line: string): CommentSource | null {
  const match = LABEL_SHAPE.exec(line);

  if (!match?.[1] || !match[2]) {
    return null;
  }

  try {
    const path: unknown = JSON.parse(match[1]);
    const from = Number(match[2]);

    return typeof path === "string" ? { path, from, to: match[3] ? Number(match[3]) : from } : null;
  } catch {
    return null;
  }
}

function parseTerminal(line: string): TerminalSource | null {
  const match = TERMINAL_SHAPE.exec(line);

  if (!match?.[1] || !match[2]) {
    return null;
  }

  try {
    const label: unknown = JSON.parse(match[1]);
    const from = Number(match[2]);

    return typeof label === "string"
      ? { label, from, to: match[3] ? Number(match[3]) : from }
      : null;
  } catch {
    return null;
  }
}

/* blocks sent before the label joined the quote */
function legacySource(label: string): CommentSource | null {
  const match = /^(.+):(\d+)(?:-(\d+))?$/.exec(label);

  if (!match?.[1] || !match[2]) {
    return null;
  }

  const from = Number(match[2]);

  return { path: match[1], from, to: match[3] ? Number(match[3]) : from };
}

function parseItem(lines: string[], index: number): ReplyComment | null {
  const [head = "", ...rest] = lines;
  const label = head.slice(`${index + 1}. `.length);
  const legacy = label.startsWith(">") ? null : legacySource(label);

  if (!label.startsWith(">") && !legacy) {
    return null;
  }

  const body = rest.map((line) => line.slice(INDENT.length));
  const quote = legacy ? [] : [unquote(label)];
  let at = 0;

  while (at < body.length && body[at]?.startsWith(">")) {
    quote.push(unquote(body[at] ?? ""));
    at += 1;
  }

  const guarded = !legacy && quote[0] === "";
  const first = legacy || guarded ? "" : (quote[0] ?? "");
  const labelled = parseSource(first);
  const terminal = labelled ? null : parseTerminal(first);

  if (guarded) {
    quote.shift();
  }

  const comment = body.slice(at).map(unescape).join("\n");

  return {
    id: `${index}`,
    quote: (labelled || terminal ? quote.slice(1) : quote).join("\n"),
    comment,
    source: legacy ?? labelled,
    ...(terminal && { terminal }),
  };
}

function splitItems(lines: string[]): string[][] | null {
  const groups: string[][] = [];

  for (const line of lines) {
    if (line.startsWith(INDENT)) {
      groups.at(-1)?.push(line);
      continue;
    }

    if (!line.startsWith(`${groups.length + 1}. `)) {
      return null;
    }

    groups.push([line]);
  }

  return groups.length > 0 ? groups : null;
}

/* null: not our block; bubble shows plain */
export function parseComments(text: string): ParsedComments | null {
  const found = [HEADER, TERMINAL_HEADER]
    .map((header) => ({ header, at: text.lastIndexOf(`\n\n${header}\n`) }))
    .filter((each) => each.at >= 0)
    .toSorted((a, b) => b.at - a.at)[0];

  if (found === undefined) {
    return null;
  }

  const { at, header } = found;
  const groups = splitItems(text.slice(at + header.length + 3).split("\n"));
  const items = groups?.map((group, index) => parseItem(group, index)) ?? [];

  if (items.length === 0 || items.some((item) => item === null)) {
    return null;
  }

  return { body: text.slice(0, at), items: items.filter((item) => item !== null) };
}
