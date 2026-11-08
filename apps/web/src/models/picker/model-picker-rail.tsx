import type { ReactElement } from "react";

import type { AgentGroup } from "../../handoff/handoff-agent-tabs.ts";
import { HarnessMark } from "../../harness/harness-mark.tsx";

/* the neighbouring agent, wrapping; null with one agent */
export function nextRailKey(
  groups: readonly AgentGroup[],
  shown: string,
  forward: boolean,
): string | null {
  if (groups.length < 2) {
    return null;
  }

  const at = groups.findIndex((group) => group.key === shown);
  const next = groups[(at + (forward ? 1 : groups.length - 1)) % groups.length];

  return next?.key ?? null;
}

/* browsing an agent does not switch to it */
export function ModelPickerRail(props: {
  groups: readonly AgentGroup[];
  shown: string;
  onView(key: string): void;
}): ReactElement | null {
  if (props.groups.length < 2) {
    return null;
  }

  return (
    <div className="model-pop-rail" role="group" aria-label="Agents">
      {props.groups.map((group) => (
        <button
          key={group.key}
          type="button"
          tabIndex={-1}
          className="model-pop-tab"
          aria-pressed={group.key === props.shown}
          aria-current={group.current ? "true" : undefined}
          aria-label={group.current ? `${group.label}, in use` : group.label}
          title={group.current ? `${group.label}, in use` : group.label}
          onClick={() => props.onView(group.key)}
        >
          <HarnessMark
            harness={group.agent.harness}
            acpAgent={group.agent.acp_agent}
            label=""
            size={17}
          />
        </button>
      ))}
    </div>
  );
}
