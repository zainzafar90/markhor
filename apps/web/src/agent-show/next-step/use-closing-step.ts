import { useSyncExternalStore } from "react";

import type { TranscriptStore } from "../../transcript/store/transcript-store.ts";
import { useBlock } from "../../transcript/view/transcript-hooks.ts";
import { closingStep } from "./next-step-pick.ts";
import { readNextStep, type NextStep } from "../show-tool-output.ts";

function useClosingBlockId(store: TranscriptStore): string | null {
  return useSyncExternalStore(store.blocks.subscribeAny, () => {
    const active = store.activeRunId();

    /* a streaming run never scans the transcript */
    if (active !== null) {
      return null;
    }

    return closingStep(store.blocks.order(), store.blocks, active)?.blockId ?? null;
  });
}

export function useClosingStep(store: TranscriptStore): { blockId: string; step: NextStep } | null {
  const blockId = useClosingBlockId(store);
  const block = useBlock(store, blockId ?? "");
  const step = block?.kind === "tool" ? readNextStep(block) : null;

  return blockId === null || step === null ? null : { blockId, step };
}
