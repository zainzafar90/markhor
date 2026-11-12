import { defaultRangeExtractor, type Range, type Virtualizer } from "@tanstack/react-virtual";
import { useCallback, useEffect, useState } from "react";

import { fillFrom } from "./transcript-row-estimate.ts";
import type { TranscriptRow } from "./transcript-rows.ts";

/* few rows on switch; rest after paint */
const FIRST_OVERSCAN = 0;
const SETTLED_OVERSCAN = 6;
const SETTLE_DELAY_MS = 150;

export function useSettledOverscan(): number {
  const [settled, setSettled] = useState(false);

  useEffect(() => {
    const timer = setTimeout(() => setSettled(true), SETTLE_DELAY_MS);

    return () => clearTimeout(timer);
  }, []);

  return settled ? SETTLED_OVERSCAN : FIRST_OVERSCAN;
}

export type OpeningFloor = {
  extract(range: Range): number[];
  fill(instance: Virtualizer<HTMLDivElement, Element>): void;
};

/* floor applies only while the bottom shows */
export function floorRange(range: Range, back: number): Range {
  return back === 0 || range.endIndex < range.count - 1
    ? range
    : { ...range, startIndex: Math.min(range.startIndex, range.count - back) };
}

/* last row first; measured rows fill the view */
export function useOpeningFloor(rows: readonly TranscriptRow[], settled: boolean): OpeningFloor {
  /* rows from the end: prepends keep it */
  const [back, setBack] = useState(0);
  const extract = useCallback(
    (range: Range) => defaultRangeExtractor(floorRange(range, settled ? 0 : back)),
    [back, settled],
  );
  const fill = useCallback(
    (instance: Virtualizer<HTMLDivElement, Element>) => {
      const items = instance.getVirtualItems();
      const first = items[0];
      const last = items.at(-1);

      if (settled || !first || !last) {
        return;
      }

      /* rows measure before the viewport ref lands */
      const view = (instance.scrollRect ?? instance.options.initialRect)?.height ?? 0;
      const next = fillFrom(rows, first.index, last.end - first.start, view);

      if (next < first.index && rows.length - next > back) {
        setBack(rows.length - next);
      }
    },
    [back, rows, settled],
  );

  return { extract, fill };
}
