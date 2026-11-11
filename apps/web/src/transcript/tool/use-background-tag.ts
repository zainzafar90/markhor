import { useCallback, useSyncExternalStore } from "react";

import { toolFactsOf } from "../../contract/run/tool-facts-contract.ts";
import type { TranscriptStore } from "../store/transcript-store.ts";
import { backgroundTag, type BackgroundTag } from "./background-tag.ts";
import type { ToolBlockData } from "./tool-detail-output.tsx";

const NEVER = (): (() => void) => () => {};

/* only background rows listen; others stay silent */
export function useBackgroundTag(
  store: TranscriptStore,
  block: ToolBlockData,
  runLive: boolean,
): BackgroundTag | null {
  const watched = toolFactsOf(block).background === true;
  const subscribe = useCallback(
    (listener: () => void) => (watched ? store.blocks.subscribeAny(listener) : NEVER()),
    [store, watched],
  );
  const snapshot = useCallback(
    () => (watched ? backgroundTag(block, store.blocks.from(block.ordinal), runLive) : null),
    [store, block, runLive, watched],
  );

  return useSyncExternalStore(subscribe, snapshot);
}
