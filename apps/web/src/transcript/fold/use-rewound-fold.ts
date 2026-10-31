import { useCallback, useMemo, useState, useSyncExternalStore } from "react";

import type { RewoundFold } from "../view/transcript-rows.ts";
import { rewoundSpans } from "./transcript-rewound.ts";
import type { TranscriptStore } from "../store/transcript-store.ts";

/* spans follow the folded flags; Show is the reader's own, per device */
export function useRewoundFold(
  store: TranscriptStore,
  order: readonly string[],
): { fold: RewoundFold; toggle(spanKey: string): void } {
  const { blocks } = store;
  const folded = useSyncExternalStore(blocks.subscribeRewound, blocks.rewoundIds);
  const [shown, setShown] = useState<ReadonlySet<string>>(new Set());
  const spans = useMemo(() => rewoundSpans(order, blocks.get, folded), [order, blocks, folded]);
  const fold = useMemo(() => ({ spans, shown }), [spans, shown]);
  const toggle = useCallback((spanKey: string) => {
    setShown((now) => {
      const next = new Set(now);

      if (!next.delete(spanKey)) {
        next.add(spanKey);
      }

      return next;
    });
  }, []);

  return { fold, toggle };
}
