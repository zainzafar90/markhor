import { approvalBlockId } from "../../contract/run/approval-contract.ts";
import type { Block } from "../../contract/run/block-contract.ts";
import type { MarkhorEvent } from "../../contract/run/event-contract.ts";
import type { BlockIndex } from "../store/transcript-blocks.ts";

type FoldLookup = Pick<BlockIndex, "get" | "nextOrdinal">;

export function foldApprovalRequested(
  event: Extract<MarkhorEvent, { type: "run.approval_requested" }>,
  lookup: FoldLookup,
): Block[] {
  const blockId = approvalBlockId(event.data.approval_id);

  if (lookup.get(blockId)) {
    return [];
  }

  const block: Block = {
    block_id: blockId,
    ordinal: lookup.nextOrdinal(),
    command_id: event.command_id,
    run_id: event.run_id,
    kind: "approval",
    ...event.data,
    status: "pending",
  };

  return [block];
}

export function foldApprovalResolved(
  event: Extract<MarkhorEvent, { type: "run.approval_resolved" }>,
  lookup: FoldLookup,
): Block[] {
  const block = lookup.get(approvalBlockId(event.data.approval_id));

  if (block?.kind !== "approval" || block.status === event.data.status) {
    return [];
  }

  return [{ ...block, status: event.data.status }];
}
