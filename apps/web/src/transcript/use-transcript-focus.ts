import type { Virtualizer } from "@tanstack/react-virtual";
import { useEffect, useLayoutEffect, useSyncExternalStore } from "react";

import type { TranscriptStore } from "./transcript-store.ts";

const FOCUS_HIGHLIGHT_MS = 2_400;

/* scrolls a jumped-to block into view, then forgets it */
export function useTranscriptFocus(
  store: TranscriptStore,
  order: readonly string[],
  virtualizer: Virtualizer<HTMLDivElement, Element>,
  unstick: () => void,
): string | null {
  const focus = useSyncExternalStore(store.subscribePhase, store.focus);
  const index = focus === null ? -1 : order.indexOf(focus);

  useLayoutEffect(() => {
    if (index < 0) {
      return;
    }

    unstick();
    virtualizer.scrollToIndex(index, { align: "center" });
  }, [index, unstick, virtualizer]);

  useEffect(() => {
    if (focus === null) {
      return;
    }

    const timer = window.setTimeout(() => store.clearFocus(), FOCUS_HIGHLIGHT_MS);

    return () => window.clearTimeout(timer);
  }, [focus, store]);

  return focus;
}
