import type { Block } from "../../contract/run/block-contract.ts";

type Listener = () => void;

/* which loaded blocks each rewind folded */
export type RewoundIndex = {
  track(before: Block | undefined, block: Block): void;
  /* tells listeners when a fold or show happened since the last call */
  notify(reason?: "blocks" | "rewind"): void;
  ids(): ReadonlySet<string>;
  by(rewindId: string): ReadonlySet<string>;
  subscribe(listener: Listener): () => void;
  reset(): void;
  listenerCount(): number;
  dispose(): void;
};

export function createRewoundIndex(): RewoundIndex {
  const byRewind = new Map<string, Set<string>>();
  const listeners = new Set<Listener>();
  let changes = 0;
  let told = 0;
  let folded: ReadonlySet<string> | null = null;

  return {
    track(before, block) {
      if (before?.rewound === block.rewound) {
        return;
      }

      changes += 1;
      folded = null;

      if (before?.rewound !== undefined) {
        byRewind.get(before.rewound)?.delete(block.block_id);
      }

      if (block.rewound !== undefined) {
        const ids = byRewind.get(block.rewound) ?? new Set<string>();

        byRewind.set(block.rewound, ids.add(block.block_id));
      }
    },
    notify(reason = "blocks") {
      if (changes !== told || reason === "rewind") {
        told = changes;
        listeners.forEach((listener) => listener());
      }
    },
    ids() {
      folded ??= new Set([...byRewind.values()].flatMap((ids) => [...ids]));

      return folded;
    },
    by: (rewindId) => byRewind.get(rewindId) ?? new Set(),
    subscribe(listener) {
      listeners.add(listener);

      return () => listeners.delete(listener);
    },
    reset() {
      byRewind.clear();
      changes += 1;
      folded = null;
    },
    listenerCount: () => listeners.size,
    dispose() {
      listeners.clear();
      byRewind.clear();
    },
  };
}
