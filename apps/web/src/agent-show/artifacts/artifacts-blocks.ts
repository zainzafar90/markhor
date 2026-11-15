import type { Block } from "../../contract/run/block-contract.ts";
import { toolFactsOf } from "../../contract/run/tool-facts-contract.ts";
import { isTurnPrompt } from "../../steer/steer-status.ts";
import type { BlockIndex } from "../../transcript/store/transcript-blocks.ts";
import { isShowFileBlock } from "../card-block.ts";

function isEditBlock(block: Block): boolean {
  return block.kind === "tool" && toolFactsOf(block).kind === "edit";
}

function relevantBlocks(blocks: Pick<BlockIndex, "order" | "get">): Block[] {
  return blocks
    .order()
    .flatMap((id) => blocks.get(id) ?? [])
    .filter((block) => isTurnPrompt(block) || isShowFileBlock(block) || isEditBlock(block));
}

function sameBlocks(a: readonly Block[], b: readonly Block[]): boolean {
  return a.length === b.length && a.every((block, index) => block === b[index]);
}

/* streamed text must not reparse cards */
export function createArtifactBlocksSnapshot(
  blocks: Pick<BlockIndex, "order" | "get">,
): () => readonly Block[] {
  let last: Block[] = [];

  return () => {
    const next = relevantBlocks(blocks);

    if (!sameBlocks(last, next)) {
      last = next;
    }

    return last;
  };
}
