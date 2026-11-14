import type { Block } from "../../contract/run/block-contract.ts";

type Reader = { order(): readonly string[]; get(blockId: string): Block | undefined };

/* queued and steer rows sit after the reply */
export function newestTurnBlock(blocks: Reader): Block | undefined {
  const order = blocks.order();

  for (let index = order.length - 1; index >= 0; index -= 1) {
    const block = blocks.get(order[index] ?? "");

    if (block && block.kind !== "user_text") {
      return block;
    }
  }

  return undefined;
}
