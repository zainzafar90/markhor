import type { ReactElement } from "react";

import { AgentLogo } from "../agents/agent-logo.tsx";
import { HARNESSES, type Harness } from "../contract/agent/harness-contract.ts";
import { Tooltip } from "../ui/tooltip.tsx";
import type { ProbeState } from "./server-probe.ts";

function agentNames(probe: ProbeState | undefined, off: boolean): readonly string[] | null {
  return off || probe?.kind !== "online" ? null : probe.agents;
}

function harnessOf(name: string): Harness {
  return HARNESSES.find((harness) => harness === name) ?? "acp";
}

export function ServerAgents(props: {
  probe: ProbeState | undefined;
  off: boolean;
}): ReactElement | null {
  const names = agentNames(props.probe, props.off);

  if (names === null) {
    return null;
  }

  if (names.length === 0) {
    return <span className="server-agents panel-label">No agents</span>;
  }

  return (
    <span className="server-agents">
      {names.map((name) => (
        <Tooltip key={name} label={name}>
          <span role="img" aria-label={name} className="server-agent">
            <AgentLogo harness={harnessOf(name)} acpAgent={name} name={name} />
          </span>
        </Tooltip>
      ))}
    </span>
  );
}
