import type { Block } from "../contract/run/block-contract.ts";
import type { BlockIndex } from "../transcript/store/transcript-blocks.ts";
import { countMatches, isBroad } from "./find-match.ts";
import { visibleText } from "./find-visible.ts";

/* as the server counts; thinking left out */
export function searchableText(block: Block): string | null {
  if (block.rewound !== undefined) {
    return null;
  }

  switch (block.kind) {
    case "user_text": {
      return block.text;
    }
    case "assistant_text": {
      return visibleText(block.text);
    }
    case "tool": {
      return `${block.input_preview}\n${block.output_preview ?? ""}`;
    }
    default: {
      return null;
    }
  }
}

function isQueued(block: Block): boolean {
  return block.kind === "user_text" && block.status === "queued";
}

/* floor up, zeros kept; rewound blocks zeroed anywhere */
export function localCounts(
  blocks: BlockIndex,
  pattern: RegExp | null,
  floor: number,
): Map<number, number> {
  const counts = new Map<number, number>();

  for (const id of blocks.rewoundIds()) {
    const block = blocks.get(id);

    if (block !== undefined) {
      counts.set(block.ordinal, 0);
    }
  }

  const order = blocks.order();

  for (let index = order.length - 1; index >= 0; index -= 1) {
    const block = blocks.get(order[index] ?? "");

    if (block === undefined) {
      continue;
    }

    /* order is by ordinal below the queued tail */
    if (block.ordinal < floor && !isQueued(block)) {
      break;
    }

    const text = searchableText(block);

    if (text !== null && block.ordinal >= floor) {
      counts.set(block.ordinal, countMatches(text, pattern));
    }
  }

  return counts;
}

export function sameCounts(
  left: ReadonlyMap<number, number>,
  right: ReadonlyMap<number, number>,
): boolean {
  if (left.size !== right.size) {
    return false;
  }

  for (const [ordinal, count] of left) {
    if (right.get(ordinal) !== count) {
      return false;
    }
  }

  return true;
}

export function loadedTotal(blocks: BlockIndex, pattern: RegExp | null, query: string): number {
  let total = 0;

  if (isBroad(query)) {
    return total;
  }

  for (const count of localCounts(blocks, pattern, 0).values()) {
    total += count;
  }

  return total;
}
