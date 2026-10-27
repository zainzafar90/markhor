import type { Block } from "../contract/block-contract.ts";
import { createActivityIndex, type ActivityView } from "./activity-index.ts";
import { byOrdinal, byPlacement, placementChanged } from "./transcript-block-order.ts";
import { blocksFrom, newestAwaiting, newestUserOrdinal } from "./transcript-block-scan.ts";
import { createRewoundIndex } from "./transcript-rewound-index.ts";
import { createTurnIndex } from "./transcript-turn-index.ts";

type Listener = () => void;

/* mutable block index; each block object is immutable */
export type BlockIndex = {
  get(blockId: string): Block | undefined;
  order(): readonly string[];
  nextOrdinal(): number;
  from(ordinal: number): readonly Block[];
  newestUserOrdinal(): number;
  rewoundBy(rewindId: string): readonly Block[];
  rewoundIds(): ReadonlySet<string>;
  subscribeRewound(listener: Listener): () => void;
  notifyRewound(): void;
  newestAwaiting(): string | null;
  newestPrompt(): Extract<Block, { kind: "user_text" }> | null;
  activity(runId: string | null): ActivityView;
  upsert(blocks: readonly Block[]): void;
  /* upserts inside notify once, when the outermost batch ends */
  batch<T>(apply: () => T): T;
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
  const rewinds = createRewoundIndex();
  const turns = createTurnIndex();
  const activity = createActivityIndex();
  let order: string[] = [];
  let maxOrdinal = 0;
  let depth = 0;
  const held = { ids: new Set<string>(), reorder: false, touched: false };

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
    rewinds.notify();

    for (const listener of anyListeners) {
      listener();
    }
  }

  function announce(ids: readonly string[], reorder: boolean): void {
    for (const id of ids) {
      notifyBlock(id);
    }

    if (reorder) {
      notifyOrder();
    }

    notifyAny();
  }

  function remember(block: Block): void {
    rewinds.track(blocks.get(block.block_id), block);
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

  return {
    get: (blockId) => blocks.get(blockId),
    order: () => order,
    nextOrdinal: () => maxOrdinal + 1,
    from: (ordinal) => blocksFrom(blocks, ordinal),
    rewoundBy: (rewindId) => [...rewinds.by(rewindId)].flatMap((id) => blocks.get(id) ?? []),
    newestUserOrdinal: () => newestUserOrdinal(blocks),
    rewoundIds: rewinds.ids,
    subscribeRewound: rewinds.subscribe,
    notifyRewound: () => rewinds.notify("rewind"),
    newestAwaiting: () => newestAwaiting(awaiting),
    newestPrompt: turns.newest,
    activity: activity.read,
    upsert(changed) {
      let reorder = false;

      for (const block of changed) {
        reorder ||= placementChanged(blocks.get(block.block_id), block);
        remember(block);
      }

      if (reorder) {
        order = [...blocks.values()].toSorted(byPlacement).map((block) => block.block_id);
      }

      if (depth > 0) {
        changed.forEach((block) => held.ids.add(block.block_id));
        held.reorder ||= reorder;
        held.touched = true;
        return;
      }

      announce(
        changed.map((block) => block.block_id),
        reorder,
      );
    },
    batch(apply) {
      depth += 1;

      try {
        return apply();
      } finally {
        depth -= 1;

        if (depth === 0 && held.touched) {
          const ids = [...held.ids];
          const reorder = held.reorder;

          held.ids.clear();
          held.reorder = false;
          held.touched = false;
          announce(ids, reorder);
        }
      }
    },
    prepend(older) {
      const fresh = older.filter((block) => !blocks.has(block.block_id)).toSorted(byOrdinal);

      if (fresh.length === 0) {
        return;
      }

      fresh.forEach(remember);
      order = [...fresh.map((block) => block.block_id), ...order];
      notifyOrder();
      notifyAny();
    },
    replaceAll(next) {
      const previous = [...blocks.keys()];

      blocks.clear();
      rewinds.reset();
      awaiting.clear();
      turns.clear();
      activity.clear();
      maxOrdinal = 0;
      next.forEach(remember);
      order = next.toSorted(byPlacement).map((block) => block.block_id);
      previous.forEach(notifyBlock);
      notifyOrder();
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
      let count = orderListeners.size + anyListeners.size + rewinds.listenerCount();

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
      rewinds.dispose();
      awaiting.clear();
      turns.clear();
      activity.clear();
      order = [];
    },
  };
}
