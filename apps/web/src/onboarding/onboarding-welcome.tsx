import type { ReactElement } from "react";

import { DOCK_AGENTS } from "./objects/agent-marks.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { HarnessMark } from "../harness/harness-mark.tsx";
import { welcomeNote } from "./onboarding-lines.ts";

/* the agents Zenro knows, as chips; the same four the dock has sockets for */
function AgentChips(): ReactElement {
  return (
    <ul className="onboarding-chips" aria-label="Agents Zenro works with">
      {DOCK_AGENTS.map((agent) => (
        <li key={agent} className="onboarding-chip">
          <HarnessMark harness={agent} size={12} />
          {HARNESS_LABEL[agent]}
        </li>
      ))}
    </ul>
  );
}

export function OnboardingWelcome(props: {
  label: string;
  steps: number;
  onStart(): void;
}): ReactElement {
  return (
    <>
      <AgentChips />
      <div className="onboarding-finish">
        <button type="button" className="button primary onboarding-start" onClick={props.onStart}>
          {props.label}
          <span className="kbd">↵</span>
        </button>
        <p className="onboarding-hint-text">{welcomeNote(props.steps)}</p>
      </div>
    </>
  );
}
