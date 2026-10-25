import { createContext, useContext, useMemo, useSyncExternalStore } from "react";

import type { Block } from "../contract/block-contract.ts";
import type { Harness } from "../contract/harness-contract.ts";
import { useActiveRunId } from "../transcript/transcript-hooks.ts";
import type { BlockIndex } from "../transcript/transcript-blocks.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import type { SteerTurn } from "./steer-gate.ts";
import { isSteerStatus } from "./steer-status.ts";

type UserBlock = Extract<Block, { kind: "user_text" }>;

/* the chat's agent, for rows below the composer */
export const ChatHarnessContext = createContext<Harness | null>(null);

export function useChatHarness(): Harness | null {
  return useContext(ChatHarnessContext);
}

/* queued and steer rows sit after the prompt */
function newestPrompt(blocks: BlockIndex): UserBlock | null {
  const order = blocks.order();

  for (let index = order.length - 1; index >= 0; index -= 1) {
    const block = blocks.get(order[index] ?? "");

    if (block?.kind === "user_text" && block.status !== "queued" && !isSteerStatus(block.status)) {
      return block;
    }
  }

  return null;
}

export function useSteerTurn(store: TranscriptStore): SteerTurn {
  const runId = useActiveRunId(store);
  const prompt = useSyncExternalStore(store.blocks.subscribeAny, () => newestPrompt(store.blocks));

  return useMemo(
    () => (runId && prompt ? { runId, status: prompt.status, text: prompt.text } : null),
    [runId, prompt],
  );
}
