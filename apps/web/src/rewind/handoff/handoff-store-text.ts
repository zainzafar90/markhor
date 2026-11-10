import type { Block } from "../../contract/run/block-contract.ts";
import type { TranscriptStore } from "../../transcript/store/transcript-store.ts";
import { buildHandoffText } from "./handoff-text.ts";

/* loaded messages from the oldest through this one */
export function handoffTextUpTo(store: TranscriptStore, blockId: string): string {
  const order = store.blocks.order();
  const end = order.indexOf(blockId);
  const blocks = order
    .slice(0, end === -1 ? 0 : end + 1)
    .flatMap((id) => store.blocks.get(id) ?? []) satisfies Block[];
  const phase = store.phase();

  return buildHandoffText(blocks, phase.kind === "ready" && phase.hasOlder);
}
