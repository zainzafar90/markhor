import { useCallback, useRef, useSyncExternalStore } from "react";

import type { FindStore } from "../find/find-types.ts";
import { blockAtOrdinal } from "../transcript/store/transcript-ordinal.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { sameIds, toolDisplaySetting, visibleOrder } from "./feel-tool-display.ts";

const NEVER = (): (() => void) => () => undefined;

export function useToolDisplayOrder(
  store: TranscriptStore,
  order: readonly string[],
  find: FindStore | null,
): readonly string[] {
  const mode = toolDisplaySetting.use();
  const last = useRef(order);
  const subscribe = useCallback(
    (listener: () => void) => {
      if (mode === "all") {
        return NEVER();
      }

      const stopBlocks = store.blocks.subscribeAny(listener);
      const stopFind = find?.subscribe(listener);

      return () => {
        stopBlocks();
        stopFind?.();
      };
    },
    [store, find, mode],
  );

  return useSyncExternalStore(subscribe, () => {
    if (mode === "all") {
      return order;
    }

    const target = find?.target() ?? null;
    const keep = target === null ? null : blockAtOrdinal(store.blocks, target.ordinal);
    const next = visibleOrder(order, store.blocks, mode, keep);

    if (!sameIds(next, last.current)) {
      last.current = next;
    }

    return last.current;
  });
}
