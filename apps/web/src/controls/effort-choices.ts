import { DEFAULT_EFFORT } from "../contract/agent/agent-controls-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import { DEFAULT_MODEL, type ModelList } from "../models/model-choices.ts";
import { AGENT_SUPPORT } from "./agent-controls.ts";

export type EffortChoices =
  | { kind: "loading" }
  | { kind: "none" }
  | { kind: "listed"; efforts: readonly string[] };

/* Default asks the agent's own default model */
export function effortChoices(list: ModelList, harness: Harness, model: string): EffortChoices {
  const fallback = AGENT_SUPPORT[harness].efforts;

  if (list.kind === "loading") {
    return fallback === null ? { kind: "loading" } : { kind: "listed", efforts: fallback };
  }

  const models = list.kind === "listed" ? (list.agent.models ?? []) : [];
  const chosen =
    models.find((each) => each.id === model) ??
    (model === DEFAULT_MODEL ? models.find((each) => each.is_default) : undefined);
  const efforts = chosen?.efforts ?? fallback;

  return efforts === null || efforts.length === 0 ? { kind: "none" } : { kind: "listed", efforts };
}

/* the chat's own effort never disappears */
export function effortOptions(choices: EffortChoices, current: string): string[] {
  const listed = choices.kind === "listed" ? [...choices.efforts] : [];
  const kept = current === DEFAULT_EFFORT || listed.includes(current) ? [] : [current];

  return [DEFAULT_EFFORT, ...listed, ...kept];
}
