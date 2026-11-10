import type { PatchLine } from "../diff-patch.ts";

/* indexes point into the unified line list */
export type SplitRow =
  | { kind: "full"; index: number }
  | { kind: "pair"; left: number | null; right: number | null };

function flush(rows: SplitRow[], dels: number[], adds: number[]): void {
  const count = Math.max(dels.length, adds.length);

  for (let at = 0; at < count; at += 1) {
    rows.push({ kind: "pair", left: dels[at] ?? null, right: adds[at] ?? null });
  }

  dels.length = 0;
  adds.length = 0;
}

/* removed lines pair with added lines by position */
export function splitRows(lines: readonly PatchLine[], hidden: ReadonlySet<number>): SplitRow[] {
  const rows: SplitRow[] = [];
  const dels: number[] = [];
  const adds: number[] = [];

  lines.forEach((line, index) => {
    if (hidden.has(index)) {
      return;
    }

    if (line.kind === "del") {
      dels.push(index);
    } else if (line.kind === "add") {
      adds.push(index);
    } else {
      flush(rows, dels, adds);
      rows.push(
        line.kind === "context"
          ? { kind: "pair", left: index, right: index }
          : { kind: "full", index },
      );
    }
  });

  flush(rows, dels, adds);

  return rows;
}
