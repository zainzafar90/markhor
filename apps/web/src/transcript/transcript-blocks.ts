import type { Block } from "../contract/block-contract.ts";
import { createTurnIndex } from "./transcript-turn-index.ts";

type Listener = () => void;

/* mutable block index; each block object is immutable */
export type BlockIndex = {
  get(blockId: string): Block | undefined;
  order(): readonly string[];
  nextOrdinal(): number;
  newestAwaiting(): string | null;
  newestPrompt(): Extract<Block, { kind: "user_text" }> | null;
  upsert(blocks: readonly Block[]): void;
  prepend(blocks: readonly Block[]): void;
  replaceAll(blocks: readonly Block[]): void;
  subscribeBlock(blockId: string, listener: Listener): () => void;
  subscribeOrder(listener: Listener): () => void;
  subscribeAny(listener: Listener): () => void;
  listenerCount(): number;
  dispose(): void;
};

function byOrdinal(left: Block, right: Block): number {
  return left.ordinal - right.ordinal;
}

function isQueued(block: Block): boolean {
  return block.kind === "user_text" && block.status === "queued";
}

/* queued messages wait below everything else */
function byPlacement(left: Block, right: Block): number {
  const pinned = Number(isQueued(left)) - Number(isQueued(right));

  return pinned === 0 ? byOrdinal(left, right) : pinned;
}

function placementChanged(previous: Block | undefined, next: Block): boolean {
  if (!previous) {
    return true;
  }

  return previous.ordinal !== next.ordinal || isQueued(previous) !== isQueued(next);
}

export function isAwaitingUser(block: Block): boolean {
  return (block.kind === "approval" || block.kind === "question") && block.status === "pending";
}

export function createBlockIndex(): BlockIndex {
  const blocks = new Map<string, Block>();
  const blockListeners = new Map<string, Set<Listener>>();
  const orderListeners = new Set<Listener>();
  const anyListeners = new Set<Listener>();
  const awaiting = new Map<string, number>();
  const turns = createTurnIndex();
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

  function remember(block: Block): void {
    blocks.set(block.block_id, block);
    turns.remember(block);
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
    newestAwaiting,
    newestPrompt: turns.newest,
    upsert(changed) {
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

      notifyAny();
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
      awaiting.clear();
      turns.clear();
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
      let count = orderListeners.size + anyListeners.size;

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
      awaiting.clear();
      turns.clear();
      order = [];
    },
  };
}
