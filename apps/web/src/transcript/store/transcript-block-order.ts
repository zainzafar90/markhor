import type { Block } from "../../contract/run/block-contract.ts";

export function byOrdinal(left: Block, right: Block): number {
  return left.ordinal - right.ordinal;
}

function isQueued(block: Block): boolean {
  return block.kind === "user_text" && block.status === "queued";
}

/* queued messages wait below everything else */
export function byPlacement(left: Block, right: Block): number {
  const pinned = Number(isQueued(left)) - Number(isQueued(right));

  return pinned === 0 ? byOrdinal(left, right) : pinned;
}

export function placementChanged(previous: Block | undefined, next: Block): boolean {
  if (!previous) {
    return true;
  }

  return previous.ordinal !== next.ordinal || isQueued(previous) !== isQueued(next);
}
