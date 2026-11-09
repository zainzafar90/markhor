import { useCallback, useSyncExternalStore, type ReactElement } from "react";

import { useSyncSnapshot } from "../../app/app-context.tsx";
import { agentName } from "../../handoff/handoff-agent-label.ts";
import type { TranscriptStore } from "../store/transcript-store.ts";
import { turnAgent } from "./transcript-turn-agent.ts";
import "../../styles/agent-origin.css";

export function AgentTurnTag(props: {
  store: TranscriptStore;
  blockId: string;
}): ReactElement | null {
  const { store, blockId } = props;
  const { environment } = useSyncSnapshot();
  const acpAgents = environment?.acp_agents;
  const read = useCallback(() => {
    const agent = turnAgent(store.blocks.order(), store.blocks.get, blockId);

    return agent === null ? null : agentName(agent, acpAgents ?? []);
  }, [store, blockId, acpAgents]);
  const name = useSyncExternalStore(store.blocks.subscribeOrder, read);

  if (name === null) {
    return null;
  }

  return (
    <p className="agent-origin-tag">
      <span className="visually-hidden">Ran by </span>
      {name}
    </p>
  );
}
