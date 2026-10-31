import type { Virtualizer } from "@tanstack/react-virtual";
import { useEffect, useLayoutEffect, useSyncExternalStore } from "react";

import { rowIndexOf, type TranscriptRow } from "./transcript-rows.ts";
import type { TranscriptStore } from "../store/transcript-store.ts";

const FOCUS_HIGHLIGHT_MS = 2_400;

type FocusActions = { unstick(): void; reveal(blockId: string): void };

/* opens its group, scrolls there, then forgets */
export function useTranscriptFocus(
  store: TranscriptStore,
  rows: readonly TranscriptRow[],
  virtualizer: Virtualizer<HTMLDivElement, Element>,
  actions: FocusActions,
): string | null {
  const { unstick, reveal } = actions;
  const focus = useSyncExternalStore(store.subscribePhase, store.focus);
  const index = focus === null ? -1 : rowIndexOf(rows, focus);

  useLayoutEffect(() => {
    if (focus !== null) {
      reveal(focus);
    }
  }, [focus, reveal]);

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
