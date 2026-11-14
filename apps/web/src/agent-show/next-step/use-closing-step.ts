import { useSyncExternalStore } from "react";

import { useOutboxEntries } from "../../app/app-context.tsx";
import type { TranscriptStore } from "../../transcript/store/transcript-store.ts";
import { useBlock, useTranscriptPhase } from "../../transcript/view/transcript-hooks.ts";
import { closingStep } from "./next-step-pick.ts";
import { hasLocalSend, isLatestReady } from "./next-step-gate.ts";
import { readNextStep, type NextStep } from "../show-tool-output.ts";

function useClosingBlockId(store: TranscriptStore, open: boolean): string | null {
  return useSyncExternalStore(store.blocks.subscribeAny, () => {
    const active = store.activeRunId();

    /* a streaming run never scans the transcript */
    if (!open || active !== null) {
      return null;
    }

    return closingStep(store.blocks.order(), store.blocks, active)?.blockId ?? null;
  });
}

export function useClosingStep(store: TranscriptStore): { blockId: string; step: NextStep } | null {
  const phase = useTranscriptPhase(store);
  const entries = useOutboxEntries();
  const open = isLatestReady(phase) && !hasLocalSend(entries, store.conversationId);
  const blockId = useClosingBlockId(store, open);
  const block = useBlock(store, blockId ?? "");
  const step = block?.kind === "tool" ? readNextStep(block) : null;

  return blockId === null || step === null ? null : { blockId, step };
}
