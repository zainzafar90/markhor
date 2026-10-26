import { DEFAULT_EFFORT } from "../contract/agent-controls-contract.ts";
import type { Harness } from "../contract/harness-contract.ts";
import { DEFAULT_MODEL } from "../models/model-choices.ts";

export type FanOutTarget = { harness: Harness; model: string | null; effort: string | null };

export function newTarget(harness: Harness): FanOutTarget {
  return { harness, model: null, effort: null };
}

export function targetFromChat(harness: Harness, model: string, effort: string): FanOutTarget {
  return {
    harness,
    model: model === DEFAULT_MODEL ? null : model,
    effort: effort === DEFAULT_EFFORT ? null : effort,
  };
}

export function shownModel(target: FanOutTarget): string {
  return target.model ?? DEFAULT_MODEL;
}

export function shownEffort(target: FanOutTarget): string {
  return target.effort ?? DEFAULT_EFFORT;
}

export function partnerTarget(chat: Harness, enabled: readonly Harness[]): FanOutTarget {
  return newTarget(enabled.find((harness) => harness !== chat) ?? chat);
}
