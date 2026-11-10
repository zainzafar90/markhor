import type { PatchLine } from "../diff-patch.ts";

export type WhitespaceView = { lines: PatchLine[]; hidden: ReadonlySet<number> };

function squeeze(text: string): string {
  return text.replaceAll(/\s+/g, "");
}

function sameText(del: PatchLine | undefined, add: PatchLine | undefined): boolean {
  return !!del && !!add && squeeze(del.text) === squeeze(add.text);
}

/* only edge runs keep order */
function collapse(
  lines: readonly PatchLine[],
  out: PatchLine[],
  hidden: Set<number>,
  at: number,
  delEnd: number,
  addEnd: number,
): void {
  const dels = delEnd - at;
  const pairs = Math.min(dels, addEnd - delEnd);
  const equal = (k: number) => sameText(lines[at + k], lines[delEnd + k]);
  let lead = 0;

  while (lead < pairs && equal(lead)) {
    lead += 1;
  }

  let tail = pairs;

  if (dels === pairs) {
    while (tail > lead && equal(tail - 1)) {
      tail -= 1;
    }
  }

  for (let k = 0; k < pairs; k += 1) {
    const del = lines[at + k];
    const add = lines[delEnd + k];

    if (!del || !add || (k >= lead && k < tail)) {
      continue;
    }

    const into = k < lead ? at + k : delEnd + k;

    out[into] = { ...add, kind: "context", oldNo: del.oldNo };
    hidden.add(k < lead ? delEnd + k : at + k);
  }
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

    collapse(lines, out, hidden, at, delEnd, addEnd);

    at = addEnd;
  }

  return { lines: out, hidden };
}

/* replacement index to hidden indexes */
export function carriedBy(
  base: readonly PatchLine[],
  hidden: ReadonlySet<number>,
): ReadonlyMap<number, readonly number[]> {
  const carried = new Map<number, number[]>();

  for (const index of hidden) {
    const kind = base[index]?.kind;
    let start = index;
    let end = index;

    while (base[start - 1]?.kind === kind) {
      start -= 1;
    }

    while (base[end]?.kind === kind) {
      end += 1;
    }

    let into = end + (index - start);

    if (kind === "add") {
      let delStart = start;

      while (base[delStart - 1]?.kind === "del") {
        delStart -= 1;
      }

      into = delStart + (index - start);
    }

    carried.set(into, [...(carried.get(into) ?? []), index]);
  }

  return carried;
}
