import { DEFAULT_EFFORT } from "../contract/agent/agent-controls-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import { DEFAULT_MODEL } from "../models/model-choices.ts";

export type ChatGroupTarget = { harness: Harness; model: string | null; effort: string | null };

export function newTarget(harness: Harness): ChatGroupTarget {
  return { harness, model: null, effort: null };
}

export function targetFromChat(harness: Harness, model: string, effort: string): ChatGroupTarget {
  return {
    harness,
    model: model === DEFAULT_MODEL ? null : model,
    effort: effort === DEFAULT_EFFORT ? null : effort,
  };
}

export function shownModel(target: ChatGroupTarget): string {
  return target.model ?? DEFAULT_MODEL;
}

export function shownEffort(target: ChatGroupTarget): string {
  return target.effort ?? DEFAULT_EFFORT;
}

export function partnerTarget(chat: Harness, enabled: readonly Harness[]): ChatGroupTarget {
  return newTarget(enabled.find((harness) => harness !== chat) ?? chat);
}
