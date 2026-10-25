import { changeFailure, NO_CHANGE, type ModelChange } from "./model-change.ts";
import {
  apply,
  observed,
  reread,
  type Observed,
  type SaveFailure,
  type SaverDeps,
} from "./model-saver-list.ts";

export type ModelSaver = {
  change(): ModelChange;
  subscribe(listener: () => void): () => void;
  choose(model: string): void;
  settled(): boolean;
};

type Attempt = { failure: SaveFailure; model: string; base: number };

const NOT_LOADED: ModelChange = {
  kind: "failed",
  message: "Not changed: the chat list has not loaded.",
};

/* persistence_failed: the write may have committed */
function isUnknown(result: SaveFailure): boolean {
  return result.kind === "unknown" || result.error.error === "persistence_failed";
}

/* the timed-out write can no longer change anything */
function settledBy(seen: Observed | null, attempt: Attempt): boolean {
  return seen !== null && (seen.revision > attempt.base || seen.model === attempt.model);
}

/* serial writes; an unknown outcome pauses later ones */
export function modelSaver(read: () => SaverDeps): ModelSaver {
  const listeners = new Set<() => void>();
  let change: ModelChange = NO_CHANGE;
  let next: string | null = null;
  let busy = false;
  let unresolved: Attempt | null = null;

  function set(value: ModelChange): void {
    change = value;
    listeners.forEach((listener) => listener());
  }

  async function send(deps: SaverDeps, model: string, base: number, replay: boolean) {
    const result = await deps.save(model, base);

    unresolved = null;

    if (result.kind === "ok") {
      apply(deps, result.value);
      return null;
    }

    deps.onFailure(result);

    if (isUnknown(result)) {
      unresolved = { failure: result, model, base };
      return replay ? changeFailure(result, deps.field) : null;
    }

    next = null;
    await reread(deps);

    /* a pick made after the rejection still counts */
    return next === null ? changeFailure(result, deps.field) : null;
  }

  /* same model and base: server dedupes replays */
  async function resolve(deps: SaverDeps, attempt: Attempt): Promise<ModelChange | null> {
    if (!(await reread(deps))) {
      return changeFailure(attempt.failure, deps.field);
    }

    if (settledBy(observed(deps), attempt)) {
      unresolved = null;
      return null;
    }

    return send(deps, attempt.model, attempt.base, true);
  }

  async function step(deps: SaverDeps): Promise<ModelChange | null> {
    if (unresolved !== null) {
      return resolve(deps, unresolved);
    }

    const seen = observed(deps);
    const model = next;

    next = null;

    if (seen === null) {
      return NOT_LOADED;
    }

    if (model === null || model === seen.model) {
      return null;
    }

    return send(deps, model, seen.revision, false);
  }

  const pending = (): boolean => next !== null || unresolved !== null;

  async function pump(): Promise<void> {
    let outcome: ModelChange = NO_CHANGE;

    busy = true;

    while (pending()) {
      const stopped = await step(read());

      if (stopped !== null) {
        outcome = stopped;
        next = null;
        break;
      }
    }

    busy = false;
    set(outcome);
  }

  return {
    change: () => change,
    settled: () => !busy && unresolved === null,
    subscribe(listener) {
      listeners.add(listener);

      return () => {
        listeners.delete(listener);
      };
    },
    choose(model) {
      const idle = !busy && unresolved === null;

      if (idle && observed(read())?.model === model) {
        set(NO_CHANGE);
        return;
      }

      next = model;
      set({ kind: "saving", model });

      if (!busy) {
        void pump();
      }
    },
  };
}
