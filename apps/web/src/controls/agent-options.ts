import type { AgentOptions } from "../contract/agent/agent-controls-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type { AgentOptionsChange } from "../contract/conversation/chat-settings-contract.ts";
import type { FootAction } from "../models/picker/model-picker-foot.tsx";

export const OPTION_FIELDS = ["fast_mode", "thinking"] as const;

export type OptionField = (typeof OPTION_FIELDS)[number];

/* "default": unset, the agent decides */
export type OptionValue = "on" | "off" | "default";

export const OPTION_LABEL: Record<OptionField, string> = {
  fast_mode: "Fast mode",
  thinking: "Thinking",
};

/* "claude-opus-4-5-20251101" -> [4, 5]; dates are not minors */
function opusVersion(model: string): [number, number] | null {
  const match = /^claude-opus-(\d+)(?:-(\d{1,2}))?(?:-|$)/.exec(model);

  return match ? [Number(match[1]), Number(match[2] ?? 0)] : null;
}

/* mirrors option-settings.rs in adapter-claude */
export function optionSupported(harness: Harness, model: string, field: OptionField): boolean {
  const base = model.split("[")[0] ?? model;

  if (harness !== "claude") {
    return false;
  }

  if (field === "thinking") {
    return base.startsWith("claude-haiku-4-5");
  }

  const version = opusVersion(base);

  if (version === null) {
    return base === "opus";
  }

  return version[0] > 4 || (version[0] === 4 && version[1] >= 5);
}

export function optionValue(options: AgentOptions | undefined, field: OptionField): OptionValue {
  const value = options?.[field];

  if (value === undefined) {
    return "default";
  }

  return value ? "on" : "off";
}

/* unset shows agent default: fast off, thinking on */
export function optionShownOn(field: OptionField, value: string): boolean {
  return field === "thinking" ? value !== "off" : value === "on";
}

export function optionChange(
  field: OptionField,
  value: string,
  expected: number,
): AgentOptionsChange {
  const picked = value === "default" ? null : value === "on";

  return {
    fast_mode: field === "fast_mode" ? picked : null,
    thinking: field === "thinking" ? picked : null,
    expected_settings_revision: expected,
  };
}

export function optionActions(
  harness: Harness,
  model: string,
  settings: Record<OptionField, { shown: string; choose(value: string): void }>,
): FootAction[] {
  return OPTION_FIELDS.filter((field) => optionSupported(harness, model, field)).map((field) => {
    const on = optionShownOn(field, settings[field].shown);

    return {
      id: field,
      label: OPTION_LABEL[field],
      checked: on,
      run: () => settings[field].choose(on ? "off" : "on"),
    };
  });
}
