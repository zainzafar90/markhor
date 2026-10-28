export type EditorRect = { top: number; bottom: number; left: number; right: number };

export type EditorRow = { start: number; end: number; line: number; top: number; left: number };

function lowerBound(start: number, end: number, after: (at: number) => boolean): number {
  while (start < end) {
    const middle = (start + end) >>> 1;

    if (after(middle)) {
      end = middle;
    } else {
      start = middle + 1;
    }
  }

  return start;
}

export function visibleEditorRows(
  text: string,
  rect: (at: number) => EditorRect,
  view: EditorRect,
): EditorRow[] {
  const rows: EditorRow[] = [];
  let from = lowerBound(0, text.length, (at) => rect(at).bottom > view.top);
  let line = 1;
  let counted = 0;

  while (from < text.length) {
    const first = rect(from);

    if (first.top >= view.bottom) {
      break;
    }

    const next = lowerBound(from + 1, text.length, (at) => rect(at).top > first.top);
    const start = lowerBound(from, next, (at) => rect(at).right > view.left);
    const end = lowerBound(start, next, (at) => rect(at).left >= view.right);

    for (
      let at = text.indexOf("\n", counted);
      at !== -1 && at < start;
      at = text.indexOf("\n", at + 1)
    ) {
      line += 1;
    }

    counted = start;

    if (start < end) {
      const placed = rect(start);

      rows.push({ start, end, line, top: placed.top, left: placed.left });
    }

    from = next;
  }

  return rows;
}
