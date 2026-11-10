import { DECLINE_HINT } from "../approvals/approval-feedback.ts";
import type { SendKey } from "../feel/feel-send-key.ts";
import type { Platform } from "../shortcuts/shortcut-combo.ts";
import { comboLabel } from "../shortcuts/shortcut-label.ts";

const PLAIN = { ctrl: false, alt: false, meta: false, key: "Enter" };

export function newLineHint(sendKey: SendKey, platform: Platform): string {
  const shift = sendKey === "enter";

  return `${comboLabel({ ...PLAIN, shift }, platform)} for a new line`;
}

/* a waiting approval turns Send into decline-with-feedback */
export function composerPlaceholder(state: {
  declining: boolean;
  running: boolean;
  agent: string;
  newLine: string | null;
}): string {
  if (state.declining) {
    return DECLINE_HINT;
  }

  const base = state.running ? "Queue a follow-up…" : `Message ${state.agent}…`;

  return state.newLine === null ? base : `${base} ${state.newLine}`;
}
