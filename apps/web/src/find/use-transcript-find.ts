import { useEffect, useMemo } from "react";

import { topRowOrdinal } from "../transcript/transcript-ordinal.ts";
import type { TranscriptRow } from "../transcript/transcript-rows.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import type { TranscriptScroll } from "../transcript/use-transcript-scroll.ts";
import type { FindStore } from "./find-types.ts";
import { useFindPaint } from "./use-find-paint.ts";
import { useFindReveal } from "./use-find-reveal.ts";

/* find's view side: start point, reveal, paint */
export function useTranscriptFind(
  find: FindStore | null,
  store: TranscriptStore,
  rows: readonly TranscriptRow[],
  scroll: TranscriptScroll,
  reveal: (blockId: string) => void,
): void {
  const { viewport, virtualizer, unstick } = scroll;
  const actions = useMemo(() => ({ reveal, unstick }), [reveal, unstick]);

  useEffect(() => {
    find?.setViewportOrdinal(() => {
      const element = viewport.current;

      return element ? topRowOrdinal(element, store.blocks) : null;
    });
  }, [find, store, viewport]);

  useFindReveal(find, store, rows, virtualizer, actions);
  useFindPaint(find, store, viewport, virtualizer);
}
