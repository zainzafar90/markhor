import type { TranscriptStore } from "../../transcript/store/transcript-store.ts";
import { captureOrdinal } from "./away-divider.ts";

type BoundaryStore = Pick<TranscriptStore, "blocks" | "phase" | "activeRunId" | "subscribePhase">;

type BoundarySource = {
  environment: { key: string };
  sync: {
    warmIds(): readonly string[];
    peek(id: string): BoundaryStore | undefined;
  };
};

export function createAwayBoundaryReader(): {
  refresh(sessions: readonly BoundarySource[]): void;
  read(): ReadonlyMap<string, number>;
  dispose(): void;
} {
  let ordinals: ReadonlyMap<string, number> = new Map();
  const watched = new Map<string, { store: BoundaryStore; stop(): void }>();

  function update(key: string, store: BoundaryStore): void {
    const next = new Map(ordinals);
    const phase = store.phase();

    if (phase.kind === "ready" && phase.window === "latest") {
      next.set(key, captureOrdinal(store));
    } else {
      next.delete(key);
    }

    ordinals = next;
  }

  return {
    refresh(sessions) {
      const keys = new Set<string>();

      for (const session of sessions) {
        for (const id of session.sync.warmIds()) {
          const key = `${session.environment.key}:${id}`;
          const store = session.sync.peek(id);

          if (store === undefined) {
            continue;
          }

          keys.add(key);

          if (watched.get(key)?.store === store) {
            continue;
          }

          watched.get(key)?.stop();
          update(key, store);

          const stopBlocks = store.blocks.subscribeAny(() => update(key, store));
          const stopPhase = store.subscribePhase(() => update(key, store));

          watched.set(key, {
            store,
            stop() {
              stopBlocks();
              stopPhase();
            },
          });
        }
      }

      for (const [key, watch] of watched) {
        if (keys.has(key)) {
          continue;
        }

        watch.stop();
        watched.delete(key);
      }

      ordinals = new Map([...ordinals].filter(([key]) => keys.has(key)));
    },
    read: () => ordinals,
    dispose() {
      watched.forEach((watch) => watch.stop());
      watched.clear();
      ordinals = new Map();
    },
  };
}
