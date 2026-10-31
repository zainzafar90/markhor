import type { Block } from "../../contract/run/block-contract.ts";
import { wording, type ActivityBlock } from "./activity-wording.ts";

export const MAX_ITEMS = 5;

export type ActivityItem = {
  id: string;
  text: string;
  state: "running" | "done" | "failed";
};

function stateOf(block: ActivityBlock, newest: Block | null): ActivityItem["state"] {
  if (block.kind === "reasoning") {
    return block === newest ? "running" : "done";
  }

  if (block.is_error === null) {
    return "running";
  }

  return block.is_error ? "failed" : "done";
}

export function activityItems(
  recent: readonly ActivityBlock[],
  newest: Block | null,
): ActivityItem[] {
  return recent.map((block) => ({
    id: block.block_id,
    text: wording(block),
    state: stateOf(block, newest),
  }));
}

/* keeps ordinal order and the newest five */
export function remembered(
  recent: readonly ActivityBlock[],
  block: ActivityBlock,
): readonly ActivityBlock[] {
  const at = recent.findIndex((item) => item.block_id === block.block_id);

  if (at >= 0) {
    return recent.with(at, block);
  }

  return [...recent, block].toSorted((a, b) => a.ordinal - b.ordinal).slice(-MAX_ITEMS);
}
