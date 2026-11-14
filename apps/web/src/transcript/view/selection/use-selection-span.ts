import { useEffect, useState, type RefObject } from "react";

import { sameSpan, spanOf, type SelectionSpan } from "./transcript-selection-span.ts";

function selectedIndices(viewport: HTMLElement): number[] {
  const selection = document.getSelection();

  if (selection === null || selection.isCollapsed || selection.rangeCount === 0) {
    return [];
  }

  const range = selection.getRangeAt(0);
  const indices: number[] = [];

  for (const row of viewport.querySelectorAll<HTMLElement>("[data-index]")) {
    if (range.intersectsNode(row)) {
      indices.push(Number(row.dataset.index));
    }
  }

  return indices;
}

/* native selection rows; the virtualizer keeps them mounted */
export function useSelectionSpan(viewport: RefObject<HTMLElement | null>): SelectionSpan | null {
  const [span, setSpan] = useState<SelectionSpan | null>(null);

  useEffect(() => {
    const update = (): void => {
      const element = viewport.current;
      const next = element === null ? null : spanOf(selectedIndices(element));

      setSpan((current) => (sameSpan(current, next) ? current : next));
    };

    document.addEventListener("selectionchange", update);

    return () => document.removeEventListener("selectionchange", update);
  }, [viewport]);

  return span;
}
