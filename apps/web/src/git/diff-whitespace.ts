import type { PatchLine } from "./diff-patch.ts";

export type WhitespaceView = { lines: PatchLine[]; hidden: ReadonlySet<number> };

function squeeze(text: string): string {
  return text.replaceAll(/\s+/g, "");
}

/* same length as input so line indexes stay valid */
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
