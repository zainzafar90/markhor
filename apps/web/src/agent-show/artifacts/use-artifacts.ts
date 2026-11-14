import { useMemo, useSyncExternalStore } from "react";

import type { Block } from "../../contract/run/block-contract.ts";
import { isTurnPrompt } from "../../steer/steer-status.ts";
import type { BlockIndex } from "../../transcript/store/transcript-blocks.ts";
import type { TranscriptStore } from "../../transcript/store/transcript-store.ts";
import { isShowFileBlock } from "../card-block.ts";
import { artifactsOf, type Artifact } from "./artifacts-list.ts";

function relevantBlocks(blocks: Pick<BlockIndex, "order" | "get">): Block[] {
  return blocks
    .order()
    .flatMap((id) => blocks.get(id) ?? [])
    .filter((block) => isTurnPrompt(block) || isShowFileBlock(block));
}

function sameBlocks(a: readonly Block[], b: readonly Block[]): boolean {
  return a.length === b.length && a.every((block, index) => block === b[index]);
}

/* streamed text must not reparse cards */
export function createArtifactsSnapshot(
  blocks: Pick<BlockIndex, "order" | "get">,
): () => readonly Artifact[] {
  let last: Block[] = [];
  let list: readonly Artifact[] = [];

  return () => {
    const next = relevantBlocks(blocks);

    if (!sameBlocks(last, next)) {
      last = next;
      list = artifactsOf(next);
    }

    return list;
  };
}

export function useArtifacts(store: TranscriptStore): readonly Artifact[] {
  const snapshot = useMemo(() => createArtifactsSnapshot(store.blocks), [store]);

  return useSyncExternalStore(store.blocks.subscribeAny, snapshot);
}
