import type { Block } from "../contract/block-contract.ts";
import { createActivityIndex, type ActivityView } from "./activity-index.ts";
import { byOrdinal, byPlacement, placementChanged } from "./transcript-block-order.ts";
import { createTurnIndex } from "./transcript-turn-index.ts";

type Listener = () => void;

/* mutable block index; each block object is immutable */
export type BlockIndex = {
  get(blockId: string): Block | undefined;
  order(): readonly string[];
  nextOrdinal(): number;
  from(ordinal: number): readonly Block[];
  /* the newest shown user message; what a rewind checks against */
  newestUserOrdinal(): number;
  rewoundBy(rewindId: string): readonly Block[];
  /* a new set whenever a block is folded or shown again */
  rewoundIds(): ReadonlySet<string>;
  subscribeRewound(listener: Listener): () => void;
  newestAwaiting(): string | null;
  newestPrompt(): Extract<Block, { kind: "user_text" }> | null;
  activity(runId: string | null): ActivityView;
  upsert(blocks: readonly Block[]): void;
  prepend(blocks: readonly Block[]): void;
  replaceAll(blocks: readonly Block[]): void;
  subscribeBlock(blockId: string, listener: Listener): () => void;
  subscribeOrder(listener: Listener): () => void;
  subscribeAny(listener: Listener): () => void;
  listenerCount(): number;
  dispose(): void;
};

export function isAwaitingUser(block: Block): boolean {
  return (block.kind === "approval" || block.kind === "question") && block.status === "pending";
}

export function createBlockIndex(): BlockIndex {
  const blocks = new Map<string, Block>();
  const blockListeners = new Map<string, Set<Listener>>();
  const orderListeners = new Set<Listener>();
  const anyListeners = new Set<Listener>();
  const awaiting = new Map<string, number>();
  const rewinds = new Map<string, Set<string>>();
  const rewoundListeners = new Set<Listener>();
  let rewound = 0;
  let folded: ReadonlySet<string> | null = null;
  const turns = createTurnIndex();
  const activity = createActivityIndex();
  let order: string[] = [];
  let maxOrdinal = 0;

  function notifyBlock(blockId: string): void {
    for (const listener of blockListeners.get(blockId) ?? []) {
      listener();
    }
  }

  function notifyOrder(): void {
    for (const listener of orderListeners) {
      listener();
    }
  }

  function notifyAny(): void {
    for (const listener of anyListeners) {
      listener();
    }
  }

  function trackRewind(before: Block | undefined, block: Block): void {
    if (before?.rewound === block.rewound) {
      return;
    }

    rewound += 1;
    folded = null;

    if (before?.rewound !== undefined) {
      rewinds.get(before.rewound)?.delete(block.block_id);
    }

    if (block.rewound !== undefined) {
      const ids = rewinds.get(block.rewound) ?? new Set<string>();

      rewinds.set(block.rewound, ids.add(block.block_id));
    }
  }

  function notifyRewound(since: number): void {
    if (rewound === since) {
      return;
    }

    for (const listener of rewoundListeners) {
      listener();
    }
  }

  function remember(block: Block): void {
    trackRewind(blocks.get(block.block_id), block);
    blocks.set(block.block_id, block);
    turns.remember(block);
    activity.remember(block);
    maxOrdinal = Math.max(maxOrdinal, block.ordinal);

    if (isAwaitingUser(block)) {
      awaiting.set(block.block_id, block.ordinal);
    } else {
      awaiting.delete(block.block_id);
    }
  }

  function newestAwaiting(): string | null {
    let newest: [string, number] | null = null;

    for (const entry of awaiting) {
      if (newest === null || entry[1] > newest[1]) {
        newest = entry;
      }
    }

    return newest?.[0] ?? null;
  }

  return {
    get: (blockId) => blocks.get(blockId),
    order: () => order,
    nextOrdinal: () => maxOrdinal + 1,
    from: (ordinal) => [...blocks.values()].filter((block) => block.ordinal >= ordinal),
    rewoundBy: (rewindId) =>
      [...(rewinds.get(rewindId) ?? [])].flatMap((id) => blocks.get(id) ?? []),
    newestUserOrdinal() {
      let newest = 0;

      for (const block of blocks.values()) {
        if (block.kind === "user_text" && block.rewound === undefined) {
          newest = Math.max(newest, block.ordinal);
        }
      }

      return newest;
    },
    rewoundIds() {
      folded ??= new Set([...rewinds.values()].flatMap((ids) => [...ids]));

      return folded;
    },
    subscribeRewound(listener) {
      rewoundListeners.add(listener);

      return () => rewoundListeners.delete(listener);
    },
    newestAwaiting,
    newestPrompt: turns.newest,
    activity: activity.read,
    upsert(changed) {
      const since = rewound;
      let reorder = false;

      for (const block of changed) {
        reorder ||= placementChanged(blocks.get(block.block_id), block);
        remember(block);
      }

      if (reorder) {
        order = [...blocks.values()].toSorted(byPlacement).map((block) => block.block_id);
      }

      for (const block of changed) {
        notifyBlock(block.block_id);
      }

      if (reorder) {
        notifyOrder();
      }

      notifyRewound(since);
      notifyAny();
    },
    prepend(older) {
      const since = rewound;
      const fresh = older.filter((block) => !blocks.has(block.block_id)).toSorted(byOrdinal);

      if (fresh.length === 0) {
        return;
      }

      fresh.forEach(remember);
      order = [...fresh.map((block) => block.block_id), ...order];
      notifyOrder();
      notifyRewound(since);
      notifyAny();
    },
    replaceAll(next) {
      const previous = [...blocks.keys()];
      const since = rewound;

      blocks.clear();
      rewinds.clear();
      rewound += 1;
      folded = null;
      awaiting.clear();
      turns.clear();
      activity.clear();
      maxOrdinal = 0;
      next.forEach(remember);
      order = next.toSorted(byPlacement).map((block) => block.block_id);
      previous.forEach(notifyBlock);
      notifyOrder();
      notifyRewound(since);
      notifyAny();
    },
    subscribeBlock(blockId, listener) {
      const listeners = blockListeners.get(blockId) ?? new Set<Listener>();

      listeners.add(listener);
      blockListeners.set(blockId, listeners);

      return () => {
        listeners.delete(listener);

        if (listeners.size === 0) {
          blockListeners.delete(blockId);
        }
      };
    },
    subscribeOrder(listener) {
      orderListeners.add(listener);

      return () => orderListeners.delete(listener);
    },
    subscribeAny(listener) {
      anyListeners.add(listener);

      return () => anyListeners.delete(listener);
    },
    listenerCount() {
      let count = orderListeners.size + anyListeners.size + rewoundListeners.size;

      for (const listeners of blockListeners.values()) {
        count += listeners.size;
      }

      return count;
    },
    dispose() {
      blocks.clear();
      blockListeners.clear();
      orderListeners.clear();
      anyListeners.clear();
      rewoundListeners.clear();
      rewinds.clear();
      awaiting.clear();
      turns.clear();
      activity.clear();
      order = [];
    },
  };
}
