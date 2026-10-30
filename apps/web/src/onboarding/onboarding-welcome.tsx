import type { ReactElement } from "react";

import { WELCOME_AGENTS } from "./onboarding-agents-list.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { HarnessMark } from "../harness/harness-mark.tsx";
import { welcomeNote } from "./onboarding-lines.ts";

function AgentChips(): ReactElement {
  return (
    <ul className="onboarding-chips" aria-label="Agents Markhor works with">
      {WELCOME_AGENTS.map((agent) => (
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
