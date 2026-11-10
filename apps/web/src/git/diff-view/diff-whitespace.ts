import type { PatchLine } from "../diff-patch.ts";

export type WhitespaceView = { lines: PatchLine[]; hidden: ReadonlySet<number> };

function squeeze(text: string): string {
  return text.replaceAll(/\s+/g, "");
}

/* same length keeps line indexes valid */
export function ignoreWhitespace(lines: readonly PatchLine[]): WhitespaceView {
  const out = [...lines];
  const hidden = new Set<number>();
  let at = 0;

  while (at < lines.length) {
    if (lines[at]?.kind !== "del") {
      at += 1;
      continue;
    }

    let delEnd = at;

    while (lines[delEnd]?.kind === "del") {
      delEnd += 1;
    }

    let addEnd = delEnd;

    while (lines[addEnd]?.kind === "add") {
      addEnd += 1;
    }

    for (let offset = 0; offset < Math.min(delEnd - at, addEnd - delEnd); offset += 1) {
      const del = lines[at + offset];
      const add = lines[delEnd + offset];

      if (del && add && squeeze(del.text) === squeeze(add.text)) {
        hidden.add(at + offset);
        out[delEnd + offset] = { ...add, kind: "context", oldNo: del.oldNo };
      }
    }

    at = addEnd;
  }

  return { lines: out, hidden };
}

/* replacement row index -> hidden rows whose notes it carries */
export function carriedBy(
  base: readonly PatchLine[],
  hidden: ReadonlySet<number>,
): ReadonlyMap<number, readonly number[]> {
  const carried = new Map<number, number[]>();

  for (const index of hidden) {
    let start = index;
    let end = index;

    while (base[start - 1]?.kind === "del") {
      start -= 1;
    }

    while (base[end]?.kind === "del") {
      end += 1;
    }

    const into = end + (index - start);

    carried.set(into, [...(carried.get(into) ?? []), index]);
  }

  return carried;
}
