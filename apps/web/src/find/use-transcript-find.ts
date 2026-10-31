import { useEffect, useMemo } from "react";

import { rowOrdinal, topRow } from "../transcript/store/transcript-ordinal.ts";
import { matchesAbove } from "./find-paint.ts";
import type { TranscriptRow } from "../transcript/view/transcript-rows.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import type { TranscriptScroll } from "../transcript/view/use-transcript-scroll.ts";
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
    find?.setViewportStart(() => {
      const element = viewport.current;
      const row = element ? topRow(element) : null;
      const key = row?.dataset["blockId"];
      const ordinal = key === undefined ? null : rowOrdinal(store.blocks, key);

      if (!element || !row || ordinal === null) {
        return null;
      }

      const top = element.getBoundingClientRect().top;

      return { ordinal, skip: matchesAbove(row, find.pattern(), top) };
    });
  }, [find, store, viewport]);

  useFindReveal(find, store, rows, virtualizer, actions);
  useFindPaint(find, store, viewport, virtualizer);
}
