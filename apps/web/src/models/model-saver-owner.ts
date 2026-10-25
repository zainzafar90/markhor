import { modelSaver, type ModelSaver } from "./model-saver.ts";
import type { SaverDeps } from "./model-saver-list.ts";

export const SAVER_GRACE_MS = 30_000;

type Owned = {
  saver: ModelSaver;
  deps: SaverDeps;
  observers: number;
  timer: ReturnType<typeof setTimeout> | null;
};

const owned = new Map<string, Owned>();

/* never drop a write in flight or unresolved */
function releaseLater(key: string, entry: Owned, graceMs: number): void {
  cancelRelease(entry);
  entry.timer = setTimeout(() => {
    entry.timer = null;

    const unwatched = owned.get(key) === entry && entry.observers === 0;

    if (unwatched && entry.saver.settled()) {
      owned.delete(key);
    }
  }, graceMs);
}

function cancelRelease(entry: Owned): void {
  if (entry.timer !== null) {
    clearTimeout(entry.timer);
    entry.timer = null;
  }
}

function own(key: string, deps: SaverDeps, graceMs: number): Owned {
  const inner = modelSaver(() => entry.deps);
  const entry: Owned = {
    deps,
    observers: 0,
    timer: null,
    saver: {
      ...inner,
      subscribe(listener) {
        const stop = inner.subscribe(listener);

        entry.observers += 1;
        cancelRelease(entry);

        return () => {
          stop();
          entry.observers -= 1;
          releaseLater(key, entry, graceMs);
        };
      },
    },
  };

  inner.subscribe(() => {
    if (entry.observers === 0) {
      releaseLater(key, entry, graceMs);
    }
  });
  releaseLater(key, entry, graceMs);

  return entry;
}

/* outlives composer remounts: one queue per chat */
export function chatModelSaver(
  envKey: string,
  deps: SaverDeps,
  graceMs = SAVER_GRACE_MS,
): ModelSaver {
  const key = JSON.stringify([envKey, deps.conversationId, deps.field]);
  const found = owned.get(key);

  if (found !== undefined) {
    found.deps = deps;
    return found.saver;
  }

  const entry = own(key, deps, graceMs);

  owned.set(key, entry);
  return entry.saver;
}
