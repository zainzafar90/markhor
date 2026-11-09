import { useCallback, useRef, useSyncExternalStore } from "react";

import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { sameIds, toolDisplaySetting, visibleOrder } from "./feel-tool-display.ts";

const NEVER = (): (() => void) => () => undefined;

/* block order minus the tool rows the device chose to hide */
export function useToolDisplayOrder(
  store: TranscriptStore,
  order: readonly string[],
): readonly string[] {
  const mode = toolDisplaySetting.use();
  const last = useRef(order);
  const subscribe = useCallback(
    (listener: () => void) => (mode === "all" ? NEVER() : store.blocks.subscribeAny(listener)),
    [store, mode],
  );

  return useSyncExternalStore(subscribe, () => {
    if (mode === "all") {
      return order;
    }

    const next = visibleOrder(order, store.blocks, mode);

    if (!sameIds(next, last.current)) {
      last.current = next;
    }

    return last.current;
  });
}
