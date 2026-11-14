import { useQueryClient } from "@tanstack/react-query";
import { useCallback, useRef, useSyncExternalStore, type ReactElement } from "react";

import { useAppSession, useSyncSnapshot } from "../../app/app-context.tsx";
import type { AgentModels } from "../../contract/agent/model-list-contract.ts";
import { modelListKey } from "../../models/model-list-queries.ts";
import { HarnessMark } from "../../harness/harness-mark.tsx";
import type { TranscriptStore } from "../store/transcript-store.ts";
import { sameTurnAgent, turnAgentLabel } from "./turn-agent-label.ts";
import { turnAgent, type TurnAgent } from "./transcript-turn-agent.ts";

/* icon is decorative; the text names the agent */
export function AgentTurnMeta(props: {
  store: TranscriptStore;
  blockId: string;
}): ReactElement | null {
  const { store, blockId } = props;
  const { environment } = useSyncSnapshot();
  const session = useAppSession();
  const client = useQueryClient();
  const last = useRef<TurnAgent | null>(null);
  const read = useCallback(() => {
    const next = turnAgent(store.blocks.order(), store.blocks.get, blockId);

    if (!sameTurnAgent(last.current, next)) {
      last.current = next;
    }

    return last.current;
  }, [store, blockId]);
  const agent = useSyncExternalStore(store.blocks.subscribeOrder, read);

  if (agent === null) {
    return null;
  }

  const cached = client.getQueryData<AgentModels>(
    modelListKey(session.environment.key, agent.harness, agent.acp_agent ?? null),
  );

  return (
    <span className="message-row-agent">
      <span className="visually-hidden">Ran by </span>
      <HarnessMark harness={agent.harness} acpAgent={agent.acp_agent} label="" size={12} />
      <span>{turnAgentLabel(agent, environment?.acp_agents ?? [], cached?.models ?? null)}</span>
    </span>
  );
}
