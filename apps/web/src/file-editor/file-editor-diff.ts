export type DiffRow = { kind: "same" | "add" | "del"; text: string };

/* past this many cells, diff is coarse */
export const MAX_DIFF_CELLS = 250_000;

function linesOf(text: string): string[] {
  if (text === "") {
    return [];
  }

  const lines = text.split("\n");

  return lines.at(-1) === "" ? lines.slice(0, -1) : lines;
}

function rows(kind: DiffRow["kind"], lines: readonly string[]): DiffRow[] {
  return lines.map((text) => ({ kind, text }));
}

function commonLength(left: readonly string[], right: readonly string[]): number {
  let at = 0;

  while (at < left.length && at < right.length && left[at] === right[at]) {
    at += 1;
  }

  return at;
}

function commonTail(left: readonly string[], right: readonly string[], head: number): number {
  let count = 0;

  while (
    count < left.length - head &&
    count < right.length - head &&
    left[left.length - 1 - count] === right[right.length - 1 - count]
  ) {
    count += 1;
  }

  return count;
}

/* longest-common-subsequence table over the differing middle */
function middle(left: readonly string[], right: readonly string[]): DiffRow[] {
  const width = right.length + 1;
  const table = new Uint32Array((left.length + 1) * width);

  for (let row = left.length - 1; row >= 0; row -= 1) {
    for (let col = right.length - 1; col >= 0; col -= 1) {
      table[row * width + col] =
        left[row] === right[col]
          ? (table[(row + 1) * width + col + 1] ?? 0) + 1
          : Math.max(table[(row + 1) * width + col] ?? 0, table[row * width + col + 1] ?? 0);
    }
  }

  const out: DiffRow[] = [];
  let row = 0;
  let col = 0;

  while (row < left.length || col < right.length) {
    const here = left[row];
    const there = right[col];

    if (here !== undefined && here === there) {
      out.push({ kind: "same", text: here });
      row += 1;
      col += 1;
    } else if (
      here !== undefined &&
      (there === undefined ||
        (table[(row + 1) * width + col] ?? 0) >= (table[row * width + col + 1] ?? 0))
    ) {
      out.push({ kind: "del", text: here });
      row += 1;
    } else if (there !== undefined) {
      out.push({ kind: "add", text: there });
      col += 1;
    }
  }

  return out;
}

export type CompactRow = DiffRow | { kind: "skip"; count: number };

export function compactRows(all: readonly DiffRow[], context: number): CompactRow[] {
  const keep = all.map(() => false);

  all.forEach((row, at) => {
    if (row.kind === "same") {
      return;
    }

    const last = Math.min(all.length - 1, at + context);

    for (let near = Math.max(0, at - context); near <= last; near += 1) {
      keep[near] = true;
    }
  });

  const out: CompactRow[] = [];
  let skipped = 0;

  all.forEach((row, at) => {
    if (!keep[at]) {
      skipped += 1;

      return;
    }

    if (skipped > 0) {
      out.push({ kind: "skip", count: skipped });
      skipped = 0;
    }

    out.push(row);
  });

  return skipped > 0 ? [...out, { kind: "skip", count: skipped }] : out;
}

/* the coarse fallback can yield a million rows; mount a bounded few */
export const MAX_SHOWN_ROWS = 2_000;

export function capRows(
  all: readonly CompactRow[],
  max: number,
): { shown: readonly CompactRow[]; hidden: number } {
  return { shown: all.slice(0, max), hidden: Math.max(0, all.length - max) };
}

export function diffLines(before: string, after: string): DiffRow[] {
  const left = linesOf(before);
  const right = linesOf(after);
  const head = commonLength(left, right);
  const tail = commonTail(left, right, head);
  const cutLeft = left.slice(head, left.length - tail);
  const cutRight = right.slice(head, right.length - tail);
  const body =
    (cutLeft.length + 1) * (cutRight.length + 1) > MAX_DIFF_CELLS
      ? [...rows("del", cutLeft), ...rows("add", cutRight)]
      : middle(cutLeft, cutRight);

  return [
    ...rows("same", left.slice(0, head)),
    ...body,
    ...rows("same", left.slice(left.length - tail)),
  ];
}
