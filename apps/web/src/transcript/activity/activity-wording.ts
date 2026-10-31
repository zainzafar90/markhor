import type { Block } from "../../contract/run/block-contract.ts";
import { thoughtLine } from "./activity-text.ts";
import { toolLabel } from "./activity-tool-label.ts";

export type ActivityBlock = Extract<Block, { kind: "tool" | "reasoning" }>;

/* blocks are immutable, so each is worded once */
const worded = new WeakMap<ActivityBlock, string>();

export function wording(block: ActivityBlock): string {
  const known = worded.get(block);

  if (known !== undefined) {
    return known;
  }

  const text = block.kind === "tool" ? toolLabel(block) : (thoughtLine(block.text) ?? "Thinking");

  worded.set(block, text);

  return text;
}
