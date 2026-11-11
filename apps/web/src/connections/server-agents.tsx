import type { ReactElement } from "react";

import type { ProbeState } from "./server-probe.ts";

function agentNames(probe: ProbeState | undefined, off: boolean): readonly string[] | null {
  return off || probe?.kind !== "online" ? null : probe.agents;
}

/* text for now; agent logos drop in here */
export function ServerAgents(props: {
  probe: ProbeState | undefined;
  off: boolean;
}): ReactElement | null {
  const names = agentNames(props.probe, props.off);

  if (names === null) {
    return null;
  }

  const text = names.length === 0 ? "No agents" : names.join(", ");

  return (
    <span className="server-agents panel-label" title={text}>
      {text}
    </span>
  );
}
