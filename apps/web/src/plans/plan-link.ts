import type { Block } from "../contract/run/block-contract.ts";
import { isPlanToolName } from "./plan-card-model.ts";

type ToolBlock = Extract<Block, { kind: "tool" }>;
type ApprovalBlock = Extract<Block, { kind: "approval" }>;

function sameRun(one: Block, other: Block): boolean {
  return one.run_id !== null && one.run_id === other.run_id;
}

export function planToolFor(blocks: readonly Block[], approval: ApprovalBlock): ToolBlock | null {
  if (!isPlanToolName(approval.tool_name)) {
    return null;
  }

  let found: ToolBlock | null = null;

  for (const block of blocks) {
    const earlier = block.ordinal < approval.ordinal && sameRun(block, approval);

    if (block.kind === "tool" && isPlanToolName(block.name) && earlier) {
      found = found === null || block.ordinal > found.ordinal ? block : found;
    }
  }

  return found;
}

export function approvalForPlan(blocks: readonly Block[], tool: ToolBlock): ApprovalBlock | null {
  let found: ApprovalBlock | null = null;

  for (const block of blocks) {
    const later = block.ordinal > tool.ordinal && sameRun(block, tool);

    if (block.kind === "approval" && isPlanToolName(block.tool_name) && later) {
      found = found === null || block.ordinal < found.ordinal ? block : found;
    }
  }

  return found;
}

/* only the newest plan can still be implemented */
export function isNewestPlan(blocks: readonly Block[], tool: ToolBlock): boolean {
  return !blocks.some(
    (block) => block.kind === "tool" && isPlanToolName(block.name) && block.ordinal > tool.ordinal,
  );
}
