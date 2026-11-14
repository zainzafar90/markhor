import type { ReactElement } from "react";

import { PlanIcon } from "../art/kind-icons.tsx";
import type { ChatSetting } from "../models/use-chat-setting.ts";
import { planToggleValue } from "./agent-controls.ts";

/* shown only while plan mode is on */
export function PlanChip(props: { plan: ChatSetting }): ReactElement | null {
  if (props.plan.shown !== "on") {
    return null;
  }

  return (
    <button
      type="button"
      className="control-trigger control-toggle plan-button"
      aria-pressed="true"
      aria-busy={props.plan.change.kind === "saving" || undefined}
      title="Plan mode is on: click to turn off"
      onClick={() => props.plan.choose(planToggleValue(props.plan.shown))}
    >
      <PlanIcon size={13} />
      <span className="mode-chip-label">Plan</span>
    </button>
  );
}
