import type { Block } from "../../contract/run/block-contract.ts";
import { userBlockId } from "../../contract/run/block-ids.ts";
import type { MarkhorEvent } from "../../contract/run/event-contract.ts";
import type { BlockIndex } from "../store/transcript-blocks.ts";

type FoldLookup = Pick<BlockIndex, "get" | "nextOrdinal">;

type SteerEvent = Extract<
  MarkhorEvent,
  { type: "command.requeued" | "command.promoted" | "run.steer_delivered" }
>;

/* a steer is placed at the end, as the server does */
export function foldAccepted(
  event: Extract<MarkhorEvent, { type: "command.accepted" }>,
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

/* promotion and delivery move the row last */
export function foldSteer(event: SteerEvent, lookup: FoldLookup): Block[] {
  const block = event.command_id === null ? undefined : lookup.get(userBlockId(event.command_id));

  if (block?.kind !== "user_text") {
    return [];
  }

  if (event.type === "command.requeued") {
    return [{ ...block, status: "queued" }];
  }

  if (event.type === "command.promoted") {
    return [{ ...block, status: "steering", ordinal: lookup.nextOrdinal() }];
  }

  return [{ ...block, status: "delivered", ordinal: lookup.nextOrdinal() }];
}
