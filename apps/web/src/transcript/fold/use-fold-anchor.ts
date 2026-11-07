import { useLayoutEffect, useRef } from "react";

import { topRow } from "../store/transcript-ordinal.ts";
import type { TranscriptRow } from "../view/transcript-rows.ts";
import type { TranscriptScroll } from "../view/use-transcript-scroll.ts";
import { foldAnchorIndex, turnSignature } from "./turn-fold-anchor.ts";

/* within this of the end means following */
const FOLLOWING_PX = 120;

/* offset: the row's top below the viewport top */
type Seen = { key: string | null; offset: number; reading: boolean };

/* keeps the reader's row height across folds */
export function useFoldAnchor(rows: readonly TranscriptRow[], scroll: TranscriptScroll): void {
  const { viewport, virtualizer } = scroll;
  const seen = useRef<Seen>({ key: null, offset: 0, reading: false });
  const folds = useRef<string | null>(null);

  useLayoutEffect(() => {
    const element = viewport.current;

    if (!element) {
      return;
    }

    const record = (): void => {
      const distance = element.scrollHeight - element.scrollTop - element.clientHeight;
      const row = topRow(element);

      seen.current = {
        key: row?.dataset["blockId"] ?? null,
        offset: row ? row.getBoundingClientRect().top - element.getBoundingClientRect().top : 0,
        reading: distance > FOLLOWING_PX,
      };
    };

    element.addEventListener("scroll", record, { passive: true });

    return () => element.removeEventListener("scroll", record);
  }, [viewport]);

  useLayoutEffect(() => {
    const signature = turnSignature(rows);
    const changed = folds.current !== null && folds.current !== signature;

    folds.current = signature;

    const { key, offset, reading } = seen.current;

    if (!changed || key === null || !reading) {
      return;
    }

    const index = foldAnchorIndex(rows, key);
    const start = virtualizer.measurementsCache[index]?.start;

    if (start !== undefined) {
      virtualizer.scrollToOffset(start - offset);
    }
  }, [rows, virtualizer]);
}
