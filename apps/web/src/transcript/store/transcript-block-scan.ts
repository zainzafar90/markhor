import type { Block } from "../../contract/run/block-contract.ts";

/* loaded blocks at or after the ordinal */
export function blocksFrom(blocks: ReadonlyMap<string, Block>, ordinal: number): Block[] {
  return [...blocks.values()].filter((block) => block.ordinal >= ordinal);
}

export function newestUserOrdinal(blocks: ReadonlyMap<string, Block>): number {
  let newest = 0;

  for (const block of blocks.values()) {
    if (block.kind === "user_text" && block.rewound === undefined) {
      newest = Math.max(newest, block.ordinal);
    }
  }

  return newest;
}

export function newestAwaiting(awaiting: ReadonlyMap<string, number>): string | null {
  let newest: [string, number] | null = null;

  for (const entry of awaiting) {
    if (newest === null || entry[1] > newest[1]) {
      newest = entry;
    }
  }

  return newest?.[0] ?? null;
}

/* the one the number keys answer */
export function oldestAwaiting(awaiting: ReadonlyMap<string, number>): string | null {
  let oldest: [string, number] | null = null;

  for (const entry of awaiting) {
    if (oldest === null || entry[1] < oldest[1]) {
      oldest = entry;
    }
  }

  return oldest?.[0] ?? null;
}
