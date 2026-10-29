import { PERMISSION_MODES, type PermissionMode } from "../contract/agent-controls-contract.ts";
import { AGENT_SUPPORT, MODE_LABEL } from "../controls/agent-controls.ts";
import type { Harness } from "../contract/harness-contract.ts";

/* the server never steps up to a less safe mode */
function safeEnough(supported: readonly PermissionMode[], picked: PermissionMode): boolean {
  const limit = PERMISSION_MODES.indexOf(picked);

  return supported.some((mode) => PERMISSION_MODES.indexOf(mode) <= limit);
}

/* why this agent cannot take the chat in its mode, else null */
export function modeBlockReason(
  harness: Harness,
  chat: { mode: string; plan: string },
): string | null {
  const support = AGENT_SUPPORT[harness];
  const picked = PERMISSION_MODES.find((mode) => mode === chat.mode);

  if (picked === undefined) {
    return null;
  }

  const wanted = chat.plan === "on" && !support.plan ? "ask" : picked;

  if (safeEnough(support.modes, wanted)) {
    return null;
  }

  const only = support.modes.map((mode) => MODE_LABEL[mode]).join(", ");

  return `Only has ${only}; this chat is in ${MODE_LABEL[picked]}`;
}
