import type { Reader } from "../contract-reader.ts";

export const PERMISSION_MODES = ["ask", "auto_accept_edits", "auto", "full_access"] as const;

export type PermissionMode = (typeof PERMISSION_MODES)[number];

export const PLAN_MODES = ["on", "off"] as const;

export type PlanMode = (typeof PLAN_MODES)[number];

/* the server passes no effort flag for this */
export const DEFAULT_EFFORT = "default";

/* "default" effort: the agent's own default */
export type AgentControls = {
  permission_mode: PermissionMode;
  plan: PlanMode;
  effort: string;
};

export const CONTROL_KEYS = ["permission_mode", "plan", "effort"] as const;

export function readControls(reader: Reader): AgentControls {
  return {
    permission_mode: reader.oneOf("permission_mode", PERMISSION_MODES),
    plan: reader.oneOf("plan", PLAN_MODES),
    effort: reader.str("effort"),
  };
}
