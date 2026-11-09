import { DEFAULT_EFFORT } from "../contract/agent/agent-controls-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import { acpAgentOfKey, harnessOfKey, keyOfAgent } from "../harness/harness-choice.ts";
import { DEFAULT_MODEL } from "../models/model-choices.ts";

export type ChatGroupTarget = {
  harness: Harness;
  /* acp only: which configured agent */
  acpAgent?: string;
  model: string | null;
  effort: string | null;
};

function withAgent(acpAgent: string | null | undefined): { acpAgent?: string } {
  return acpAgent === null || acpAgent === undefined ? {} : { acpAgent };
}

export function targetFromKey(key: string): ChatGroupTarget | null {
  const harness = harnessOfKey(key);

  return harness === null
    ? null
    : { harness, ...withAgent(acpAgentOfKey(key)), model: null, effort: null };
}

export function targetKey(target: Pick<ChatGroupTarget, "harness" | "acpAgent">): string {
  return keyOfAgent(target.harness, target.acpAgent ?? null);
}

export function targetFromChat(
  harness: Harness,
  model: string,
  effort: string,
  acpAgent?: string | null,
): ChatGroupTarget {
  return {
    harness,
    ...withAgent(acpAgent),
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

/* keys: harness names, or acp:<id> */
export function partnerTarget(chat: string, keys: readonly string[]): ChatGroupTarget | null {
  return targetFromKey(keys.find((key) => key !== chat) ?? chat);
}
