import { useMemo, useSyncExternalStore } from "react";

import type { TranscriptStore } from "../store/transcript-store.ts";
import { stepImages, type StepImage } from "./step-image.ts";
import { memberSource } from "../tool/tool-summary-source.ts";

const NONE: readonly StepImage[] = [];

/* a live group's images; follows its members */
export function useGroupImages(
  store: TranscriptStore,
  members: readonly string[],
): readonly StepImage[] {
  const source = useMemo(
    () => memberSource(store.blocks, members, (blocks) => JSON.stringify(stepImages(blocks))),
    [store, members],
  );
  const joined = useSyncExternalStore(source.subscribe, source.snapshot);

  return useMemo((): StepImage[] => JSON.parse(joined), [joined]);
}

/* a finished turn does not change; read once */
export function useFoldImages(
  store: TranscriptStore,
  ids: readonly string[],
): readonly StepImage[] {
  return useMemo(() => {
    const found = stepImages(ids.map((id) => store.blocks.get(id)));

    return found.length === 0 ? NONE : found;
  }, [store, ids]);
}
