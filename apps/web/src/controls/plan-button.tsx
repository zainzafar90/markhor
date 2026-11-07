import type { ReactElement } from "react";

import { PlanIcon } from "../art/kind-icons.tsx";
import type { ChatSetting } from "../models/use-chat-setting.ts";
import { planToggleValue } from "./agent-controls.ts";

export function PlanButton(props: { plan: ChatSetting }): ReactElement {
  const on = props.plan.shown === "on";

  return (
    <button
      type="button"
      className="control-trigger control-toggle plan-button"
      aria-pressed={on}
      aria-busy={props.plan.change.kind === "saving" || undefined}
      title={on ? "Plan mode: the agent plans and does not edit" : "Turn on plan mode"}
      onClick={() => props.plan.choose(planToggleValue(props.plan.shown))}
    >
      <PlanIcon size={13} />
      {on && <span className="mode-chip-label">Plan</span>}
    </button>
  );
}
