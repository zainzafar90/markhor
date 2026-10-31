import type { ReactElement } from "react";

import type { TranscriptStore } from "../store/transcript-store.ts";
import { useAgentOrigin } from "./use-agent-origin.ts";
import "../../styles/agent-origin.css";

export function AgentOriginTag(props: {
  store: TranscriptStore;
  blockId: string;
}): ReactElement | null {
  const hint = useAgentOrigin(props.store, props.blockId);

  if (hint === null) {
    return null;
  }

  return (
    <p className="agent-origin-tag" title={hint}>
      from an agent
      <span className="visually-hidden">, {hint}</span>
    </p>
  );
}
