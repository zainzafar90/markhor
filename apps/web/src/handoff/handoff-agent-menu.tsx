import { useState, type ReactElement } from "react";

import { useSyncSnapshot } from "../app/app-context.tsx";
import type { AgentRef } from "../contract/handoff-contract.ts";
import { ControlMenu } from "../controls/control-menu.tsx";
import { acpKey, optionLabel } from "../harness/harness-choice.ts";
import { AGENT_MENU_ID } from "./handoff-open.ts";
import { switchItems } from "./handoff-picker-items.ts";
import { useAgentChoices } from "./use-agent-choices.ts";
import type { AgentSwitch } from "./use-agent-switch.ts";

export function HandoffAgentMenu(props: {
  current: AgentRef;
  pendingFrom: AgentRef | null;
  agentSwitch: AgentSwitch;
}): ReactElement {
  const { current, agentSwitch } = props;
  const { environment } = useSyncSnapshot();
  const [wanted, setWanted] = useState(false);
  const agents = useAgentChoices(wanted);
  const key = current.acp_agent === undefined ? current.harness : acpKey(current.acp_agent);
  const label = optionLabel(key, environment?.acp_agents ?? []);

  return (
    <ControlMenu
      id={AGENT_MENU_ID}
      label="Agent"
      shown={label}
      items={switchItems({
        current,
        pendingFrom: props.pendingFrom,
        agents,
        reason: agentSwitch.reason,
        pick: agentSwitch.choose,
      })}
      busy={agentSwitch.working}
      onWanted={() => setWanted(true)}
    />
  );
}
