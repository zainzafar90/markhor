export type HandoffKind = "fix-checks" | "address-review" | "resolve-conflicts";

const start = (kind: HandoffKind): string => `<!-- markhor-handoff:${kind} -->`;
const end = (kind: HandoffKind): string => `<!-- /markhor-handoff:${kind} -->`;

export function wrapBlock(kind: HandoffKind, body: string): string {
  return `${start(kind)}\n${body}\n${end(kind)}`;
}

/* only whole lines count, so a quoted marker never matches */
function findBlock(lines: readonly string[], kind: HandoffKind): [number, number] | null {
  const from = lines.indexOf(start(kind));

  if (from < 0) {
    return null;
  }

  const to = lines.indexOf(end(kind), from + 1);

  return to < 0 ? null : [from, to];
}

/* replaces this kind's earlier block, else goes below the user's text */
export function applyBlock(text: string, kind: HandoffKind, block: string): string {
  const lines = text.split("\n");
  const found = findBlock(lines, kind);

  if (found !== null) {
    const [from, to] = found;

    return [...lines.slice(0, from), block, ...lines.slice(to + 1)].join("\n");
  }

  return text.trim() === "" ? block : `${text.trimEnd()}\n\n${block}`;
}
