import { readExact, type Reader } from "../contract-reader.ts";

export const PERMISSION_MODES = ["ask", "auto_accept_edits", "auto", "full_access"] as const;

export type PermissionMode = (typeof PERMISSION_MODES)[number];

export const PLAN_MODES = ["on", "off"] as const;

export type PlanMode = (typeof PLAN_MODES)[number];

/* the server passes no effort flag for this */
export const DEFAULT_EFFORT = "default";

/* absent: the agent's own default */
export type AgentOptions = { fast_mode?: boolean; thinking?: boolean };

/* "default" effort: the agent's own default */
export type AgentControls = {
  permission_mode: PermissionMode;
  plan: PlanMode;
  effort: string;
  agent_options?: AgentOptions;
};

export const CONTROL_KEYS = ["permission_mode", "plan", "effort"] as const;

function readAgentOptions(value: unknown, path: string): AgentOptions {
  const options = readExact(value, path, []);
  const fast = options.nullableBool("fast_mode");
  const thinking = options.nullableBool("thinking");

  return {
    ...(fast === null ? {} : { fast_mode: fast }),
    ...(thinking === null ? {} : { thinking }),
  };
}

export function readControls(reader: Reader): AgentControls {
  const options = reader.raw("agent_options");

  return {
    permission_mode: reader.oneOf("permission_mode", PERMISSION_MODES),
    plan: reader.oneOf("plan", PLAN_MODES),
    effort: reader.str("effort"),
    ...(options === undefined
      ? {}
      : { agent_options: readAgentOptions(options, `${reader.path}.agent_options`) }),
  };
}
