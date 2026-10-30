import { useId, useState, type ReactElement } from "react";

import { agentsSummary } from "./onboarding-agents-model.ts";
import { OnboardingAgents } from "./onboarding-agents.tsx";
import { ExpandRow } from "./onboarding-row.tsx";
import type { OnboardingScan } from "./use-onboarding-scan.ts";

export function OnboardingAgentsRow(props: {
  scan: OnboardingScan;
  chatIds: ReadonlyMap<string, string>;
  onShowTerminal(chatId: string): void;
}): ReactElement {
  const id = useId();
  const [open, setOpen] = useState(false);
  const summary = agentsSummary(props.scan.machines);

  return (
    <ExpandRow
      id={id}
      label="Agents"
      note={summary.reason}
      summary={summary.value}
      open={open}
      onToggle={() => setOpen(!open)}
    >
      <OnboardingAgents
        scan={props.scan}
        chatIds={props.chatIds}
        onShowTerminal={props.onShowTerminal}
      />
    </ExpandRow>
  );
}
