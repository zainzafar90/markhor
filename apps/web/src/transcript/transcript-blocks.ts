import type { Block } from "../contract/block-contract.ts";

type Listener = () => void;

/* mutable block index; each block object is immutable */
export type BlockIndex = {
  get(blockId: string): Block | undefined;
  order(): readonly string[];
  nextOrdinal(): number;
  upsert(blocks: readonly Block[]): void;
  prepend(blocks: readonly Block[]): void;
  replaceAll(blocks: readonly Block[]): void;
  subscribeBlock(blockId: string, listener: Listener): () => void;
  subscribeOrder(listener: Listener): () => void;
  subscribeAny(listener: Listener): () => void;
};

function byOrdinal(left: Block, right: Block): number {
  return left.ordinal - right.ordinal;
}

export function createBlockIndex(): BlockIndex {
  const blocks = new Map<string, Block>();
  const blockListeners = new Map<string, Set<Listener>>();
  const orderListeners = new Set<Listener>();
  const anyListeners = new Set<Listener>();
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
    maxOrdinal = Math.max(maxOrdinal, block.ordinal);
  }

  return {
    get: (blockId) => blocks.get(blockId),
    order: () => order,
    nextOrdinal: () => maxOrdinal + 1,
    upsert(changed) {
      const added: Block[] = [];

      for (const block of changed) {
        if (!blocks.has(block.block_id)) {
          added.push(block);
        }

        remember(block);
      }

      if (added.length > 0) {
        order = [...order, ...added.toSorted(byOrdinal).map((block) => block.block_id)];
      }

      for (const block of changed) {
        notifyBlock(block.block_id);
      }

      if (added.length > 0) {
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
      maxOrdinal = 0;
      next.forEach(remember);
      order = next.toSorted(byOrdinal).map((block) => block.block_id);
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
  };
}
