import {
  DEFAULT_EFFORT,
  PERMISSION_MODES,
  type AgentControls,
  type PermissionMode,
} from "../contract/agent/agent-controls-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type { ModeIconName } from "../art/mode-icons.tsx";

/* mirrors the server table in agent-controls.rs */
type AgentSupport = {
  modes: readonly PermissionMode[];
  native: PermissionMode;
  plan: boolean;
  /* used when the model list says nothing */
  efforts: readonly string[] | null;
};

const ALL = PERMISSION_MODES;

export const AGENT_SUPPORT: Record<Harness, AgentSupport> = {
  claude: { modes: ALL, native: "ask", plan: true, efforts: null },
  codex: { modes: ALL, native: "auto_accept_edits", plan: false, efforts: null },
  opencode: {
    modes: ["ask", "auto_accept_edits", "full_access"],
    native: "full_access",
    plan: true,
    efforts: null,
  },
  pi: {
    modes: ["full_access"],
    native: "full_access",
    plan: false,
    efforts: ["off", "minimal", "low", "medium", "high", "xhigh", "max"],
  },
  /* print mode declines approvals; it cannot ask */
  cursor: { modes: ["full_access"], native: "full_access", plan: true, efforts: null },
  acp: {
    modes: ["ask", "auto_accept_edits", "full_access"],
    native: "ask",
    plan: false,
    efforts: null,
  },
  fake: { modes: ALL, native: "ask", plan: true, efforts: null },
};

export const MODE_LABEL: Record<PermissionMode, string> = {
  ask: "Ask",
  auto_accept_edits: "Accept edits",
  auto: "Auto",
  full_access: "Full access",
};

/* the footer has room for short names only */
export const MODE_SHORT: Record<PermissionMode, string> = {
  ...MODE_LABEL,
  auto_accept_edits: "Accept edits",
};

export const MODE_HINT: Record<PermissionMode, string> = {
  ask: "Approve edits and commands",
  auto_accept_edits: "Edits run; commands ask",
  auto: "The agent's reviewer decides",
  full_access: "Nothing asks",
};

const MODE_ICON: Record<PermissionMode, ModeIconName> = {
  ask: "lock",
  auto_accept_edits: "pen",
  auto: "sparkles",
  full_access: "shield-off",
};

export function modeIcon(mode: PermissionMode): ModeIconName {
  return MODE_ICON[mode];
}

export function planToggleValue(shown: string): "on" | "off" {
  return shown === "on" ? "off" : "on";
}

export function nativeControls(harness: Harness): AgentControls {
  return { permission_mode: AGENT_SUPPORT[harness].native, plan: "off", effort: DEFAULT_EFFORT };
}

/* the quiet default: no permissions chip */
export function inNativeMode(harness: Harness, shown: string): boolean {
  return shown === AGENT_SUPPORT[harness].native;
}

export function effortLabel(effort: string): string {
  return effort === DEFAULT_EFFORT ? "Default effort" : effort;
}
