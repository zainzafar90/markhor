import { useState, type ReactElement } from "react";

import { useAccounts } from "../accounts/use-accounts.ts";
import { useSyncSnapshot } from "../app/app-context.tsx";
import type { AgentRef } from "../contract/transfer/handoff-contract.ts";
import { ControlMenu } from "../controls/control-menu.tsx";
import { accountLabel } from "../accounts/accounts-model.ts";
import { acpKey, optionLabel } from "../harness/harness-choice.ts";
import { modeBlockReason } from "./handoff-mode-block.ts";
import { AGENT_MENU_ID } from "./handoff-open.ts";
import { switchItems } from "./handoff-picker-items.ts";
import { useAgentChoices } from "./use-agent-choices.ts";
import type { AgentSwitch } from "./use-agent-switch.ts";

export function HandoffAgentMenu(props: {
  current: AgentRef;
  pendingFrom: AgentRef | null;
  agentSwitch: AgentSwitch;
  chat: { mode: string; plan: string };
}): ReactElement {
  const { current, agentSwitch } = props;
  const { environment } = useSyncSnapshot();
  const [wanted, setWanted] = useState(false);
  const agents = useAgentChoices(wanted);
  const accounts = useAccounts(current.account !== undefined);
  const key = current.acp_agent === undefined ? current.harness : acpKey(current.acp_agent);
  const base = optionLabel(key, environment?.acp_agents ?? []);
  const label =
    current.account === undefined ? base : `${base} · ${accountLabel(current.account, accounts)}`;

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
        modeBlock: (agent) => modeBlockReason(agent.harness, props.chat),
        pick: agentSwitch.choose,
      })}
      busy={agentSwitch.working}
      onWanted={() => setWanted(true)}
    />
  );
}
