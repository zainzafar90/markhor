import type { Block } from "../contract/run/block-contract.ts";
import type { BlockIndex } from "../transcript/store/transcript-blocks.ts";

export type AssistantBlock = Extract<Block, { kind: "assistant_text" }>;

/* only the run's own reply text: never thinking, tools or folded blocks */
export function replyBlocks(
  blocks: Pick<BlockIndex, "get" | "order">,
  runId: string,
): AssistantBlock[] {
  const found: AssistantBlock[] = [];

  for (const blockId of blocks.order()) {
    const block = blocks.get(blockId);

    if (block?.kind === "assistant_text" && block.run_id === runId && block.rewound === undefined) {
      found.push(block);
    }
  }

  return found.toSorted((left, right) => left.ordinal - right.ordinal);
}
