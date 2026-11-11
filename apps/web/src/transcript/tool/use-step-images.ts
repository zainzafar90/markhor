import { useMemo, useSyncExternalStore } from "react";

import type { TranscriptStore } from "../store/transcript-store.ts";
import { stepImagePaths } from "./step-image.ts";
import { memberSource } from "./tool-summary-source.ts";

const NONE: readonly string[] = [];

/* a live group's images; follows its members */
export function useGroupImages(store: TranscriptStore, members: readonly string[]): string[] {
  const source = useMemo(
    () => memberSource(store.blocks, members, (blocks) => stepImagePaths(blocks).join("\n")),
    [store, members],
  );
  const joined = useSyncExternalStore(source.subscribe, source.snapshot);

  return useMemo(() => (joined === "" ? [] : joined.split("\n")), [joined]);
}

/* a finished turn does not change; read once */
export function useFoldImages(store: TranscriptStore, ids: readonly string[]): readonly string[] {
  return useMemo(() => {
    const found = stepImagePaths(ids.map((id) => store.blocks.get(id)));

    return found.length === 0 ? NONE : found;
  }, [store, ids]);
}
