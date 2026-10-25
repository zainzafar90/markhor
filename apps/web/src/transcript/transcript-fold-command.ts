import type { Block } from "../contract/block-contract.ts";
import { userBlockId } from "../contract/block-ids.ts";
import type { ZenroEvent } from "../contract/event-contract.ts";
import type { BlockIndex } from "./transcript-blocks.ts";

type FoldLookup = Pick<BlockIndex, "get" | "nextOrdinal">;

type SteerEvent = Extract<ZenroEvent, { type: "command.requeued" | "run.steer_delivered" }>;

/* a steer is placed at the end, as the server does */
export function foldAccepted(
  event: Extract<ZenroEvent, { type: "command.accepted" }>,
  lookup: FoldLookup,
): Block[] {
  const receipt = event.data;
  const blockId = userBlockId(receipt.command_id);

  if (receipt.kind === "interrupt" || lookup.get(blockId)) {
    return [];
  }

  const block: Block = {
    block_id: blockId,
    ordinal: lookup.nextOrdinal(),
    command_id: receipt.command_id,
    run_id: null,
    kind: "user_text",
    text: receipt.text,
    status: receipt.kind === "steer" ? "steering" : "queued",
    recovery: null,
    sent_at: receipt.accepted_at,
    ...(receipt.attachments && { attachments: receipt.attachments }),
  };

  return [block];
}

/* delivery moves the row to the end, like run.started */
export function foldSteer(event: SteerEvent, lookup: FoldLookup): Block[] {
  const block = event.command_id === null ? undefined : lookup.get(userBlockId(event.command_id));

  if (block?.kind !== "user_text") {
    return [];
  }

  if (event.type === "command.requeued") {
    return [{ ...block, status: "queued" }];
  }

  return [{ ...block, status: "delivered", ordinal: lookup.nextOrdinal() }];
}
