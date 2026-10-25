import { modelSaver, type ModelSaver } from "./model-saver.ts";
import type { SaverDeps } from "./model-saver-list.ts";

type Owned = { saver: ModelSaver; deps: SaverDeps };

const owned = new Map<string, Owned>();

/* outlives composer remounts: one queue per chat */
export function chatModelSaver(envKey: string, deps: SaverDeps): ModelSaver {
  const key = JSON.stringify([envKey, deps.conversationId]);
  const found = owned.get(key);

  if (found !== undefined) {
    found.deps = deps;
    return found.saver;
  }

  const entry: Owned = { saver: modelSaver(() => entry.deps), deps };

  owned.set(key, entry);
  return entry.saver;
}
