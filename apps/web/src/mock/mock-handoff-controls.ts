import {
  DEFAULT_EFFORT,
  type AgentControls,
  type PermissionMode,
} from "../contract/agent/agent-controls-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import { AGENT_SUPPORT, MODE_LABEL } from "../controls/agent-controls.ts";

const STEP_DOWN: readonly PermissionMode[] = ["full_access", "auto", "auto_accept_edits", "ask"];

function supported(mode: PermissionMode, target: Harness): PermissionMode {
  const modes = AGENT_SUPPORT[target].modes;
  const from = STEP_DOWN.indexOf(mode);

  return STEP_DOWN.slice(from).find((each) => modes.includes(each)) ?? "ask";
}

export function carryMockControls(
  controls: AgentControls,
  target: Harness,
  agent: string,
  effort: string | null,
): { controls: AgentControls; note?: string } {
  const planLost = controls.plan === "on" && !AGENT_SUPPORT[target].plan;
  const mode = planLost ? "ask" : supported(controls.permission_mode, target);
  const next: AgentControls = {
    permission_mode: mode,
    plan: planLost ? "off" : controls.plan,
    effort: effort ?? DEFAULT_EFFORT,
  };

  if (planLost) {
    return { controls: next, note: `${MODE_LABEL.ask} (no plan mode on ${agent})` };
  }

  if (mode !== controls.permission_mode) {
    const lost = MODE_LABEL[controls.permission_mode];

    return { controls: next, note: `${MODE_LABEL[mode]} (no ${lost} on ${agent})` };
  }

  return { controls: next };
}
