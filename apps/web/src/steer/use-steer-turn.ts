import { createContext, useContext, useMemo, useSyncExternalStore } from "react";

import type { Harness } from "../contract/agent/harness-contract.ts";
import { useActiveRunId } from "../transcript/view/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import type { SteerTurn } from "./steer-gate.ts";

/* the chat's agent, for rows below the composer */
export const ChatHarnessContext = createContext<Harness | null>(null);

export const ChatAcpAgentContext = createContext<string | undefined>(undefined);

export function useChatAcpAgent(): string | undefined {
  return useContext(ChatAcpAgentContext);
}

export function useChatHarness(): Harness | null {
  return useContext(ChatHarnessContext);
}

export function useSteerTurn(store: TranscriptStore): SteerTurn {
  const runId = useActiveRunId(store);
  const prompt = useSyncExternalStore(store.blocks.subscribeAny, store.blocks.newestPrompt);

  return useMemo(
    () => (runId && prompt ? { runId, status: prompt.status, text: prompt.text } : null),
    [runId, prompt],
  );
}
