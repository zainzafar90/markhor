import { useLayoutEffect, useRef } from "react";

import { topRow } from "../store/transcript-ordinal.ts";
import type { TranscriptRow } from "../view/transcript-rows.ts";
import type { TranscriptScroll } from "../view/use-transcript-scroll.ts";
import { foldAnchorIndex } from "./turn-fold-anchor.ts";

/* within this of the end means following */
const FOLLOWING_PX = 120;

type Seen = { key: string | null; reading: boolean };

/* keeps readers on a turn that folds */
export function useFoldAnchor(rows: readonly TranscriptRow[], scroll: TranscriptScroll): void {
  const { viewport, virtualizer } = scroll;
  const seen = useRef<Seen>({ key: null, reading: false });

  useLayoutEffect(() => {
    const element = viewport.current;

    if (!element) {
      return;
    }

    const record = (): void => {
      const distance = element.scrollHeight - element.scrollTop - element.clientHeight;

      seen.current = {
        key: topRow(element)?.dataset["blockId"] ?? null,
        reading: distance > FOLLOWING_PX,
      };
    };

    element.addEventListener("scroll", record, { passive: true });

    return () => element.removeEventListener("scroll", record);
  }, [viewport]);

  useLayoutEffect(() => {
    const { key, reading } = seen.current;

    if (key === null || !reading) {
      return;
    }

    const index = foldAnchorIndex(rows, key);

    if (index < 0) {
      return;
    }

    seen.current = { key: null, reading };
    virtualizer.scrollToIndex(index, { align: "start" });
  }, [rows, virtualizer]);
}
