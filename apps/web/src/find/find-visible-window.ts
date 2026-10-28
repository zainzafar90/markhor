type Vertical = { top: number; bottom: number };

type Rectangle = Vertical & { left: number; right: number };

export function visibleTextWindow(
  length: number,
  rectAt: (at: number) => Rectangle,
  view: Rectangle,
): { start: number; end: number } {
  const vertical = visibleWindow(length, rectAt, view);

  if (
    vertical.start >= vertical.end ||
    rectAt(vertical.start).top !== rectAt(vertical.end - 1).top
  ) {
    return vertical;
  }

  const horizontal = visibleWindow(
    vertical.end - vertical.start,
    (at) => {
      const rect = rectAt(vertical.start + at);

      return { top: rect.left, bottom: rect.right };
    },
    { top: view.left, bottom: view.right },
  );

  return { start: vertical.start + horizontal.start, end: vertical.start + horizontal.end };
}

export function visibleWindow(
  length: number,
  rectAt: (at: number) => Vertical,
  view: Vertical,
): { start: number; end: number } {
  function firstAfter(before: (box: Vertical) => boolean): number {
    let low = 0;
    let high = length;

    while (low < high) {
      const middle = Math.floor((low + high) / 2);

      if (before(rectAt(middle))) {
        low = middle + 1;
      } else {
        high = middle;
      }
    }

    return low;
  }

  return {
    start: firstAfter((box) => box.bottom < view.top),
    end: firstAfter((box) => box.top <= view.bottom),
  };
}
