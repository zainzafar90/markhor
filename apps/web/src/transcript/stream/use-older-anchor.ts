import type { Virtualizer } from "@tanstack/react-virtual";
import { useCallback, useLayoutEffect, useRef, type RefObject } from "react";

import { firstBlockId, rowIndexOf, type TranscriptRow } from "../view/transcript-rows.ts";
import type { TranscriptStore } from "../store/transcript-store.ts";

type Anchor = { blockId: string; offset: number; firstKey: string | undefined };

/* keeps the reading position when older pages prepend */
export function useOlderAnchor(
  store: TranscriptStore,
  rows: readonly TranscriptRow[],
  virtualizer: Virtualizer<HTMLDivElement, Element>,
  viewport: RefObject<HTMLDivElement | null>,
): { saveAnchor(): void; loadOlder(): void } {
  const anchor = useRef<Anchor | null>(null);

  const saveAnchor = useCallback(() => {
    const element = viewport.current;
    const first = virtualizer
      .getVirtualItems()
      .find((item) => item.end > (element?.scrollTop ?? 0));
    const row = first === undefined ? undefined : rows[first.index];

    if (first && row) {
      anchor.current = {
        blockId: firstBlockId(row),
        offset: first.start - (element?.scrollTop ?? 0),
        firstKey: rows[0]?.key,
      };
    }
  }, [rows, viewport, virtualizer]);

  const loadOlder = useCallback(() => {
    saveAnchor();
    void store.loadOlder();
  }, [saveAnchor, store]);

  useLayoutEffect(() => {
    const saved = anchor.current;

    if (!saved || saved.firstKey === rows[0]?.key) {
      return;
    }

    anchor.current = null;

    const index = rowIndexOf(rows, saved.blockId);
    const start = virtualizer.measurementsCache[index]?.start;

    if (start !== undefined) {
      virtualizer.scrollToOffset(start - saved.offset);
    }
  }, [rows, virtualizer]);

  return { saveAnchor, loadOlder };
}
