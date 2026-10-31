import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import type { FindStore, FindTarget } from "./find-types.ts";

export async function loadFindTarget(
  find: FindStore,
  store: TranscriptStore,
  target: FindTarget,
): Promise<void> {
  const result = await store.loadAround(target.ordinal);

  if (find.target() === target && result === "missing") {
    find.drop(target.ordinal);
  }
}
