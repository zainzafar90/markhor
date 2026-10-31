import type { Block } from "../contract/run/block-contract.ts";

type Ordered = { blocks: Block[]; positions: Map<string, number> };

export function upsertBlocks(conversation: Ordered, changed: readonly Block[]): void {
  for (const block of changed) {
    const position = conversation.positions.get(block.block_id);

    if (position === undefined) {
      conversation.positions.set(block.block_id, conversation.blocks.length);
      conversation.blocks.push(block);
    } else if (conversation.blocks[position]?.ordinal === block.ordinal) {
      conversation.blocks[position] = block;
    } else {
      reposition(conversation, position, block);
    }
  }
}

/* pages read by ordinal, so keep them sorted */
function reposition(conversation: Ordered, position: number, block: Block): void {
  conversation.blocks.splice(position, 1);
  conversation.blocks.push(block);
  conversation.blocks.sort((left, right) => left.ordinal - right.ordinal);
  conversation.positions.clear();
  conversation.blocks.forEach((each, index) => conversation.positions.set(each.block_id, index));
}
