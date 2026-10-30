import type { AgentModels } from "../contract/model-list-contract.ts";

/* the server passes no model flag for this */
export const DEFAULT_MODEL = "default";

export const MAX_MODEL_LENGTH = 128;

/* mirrors the server rule: an argv value */
const MODEL_ID = /^[A-Za-z0-9._:/@[\]-]+$/;

export type ModelChoice = { id: string; label: string; hint: string | null };

export type ModelList =
  | { kind: "loading" }
  | { kind: "listed"; agent: AgentModels }
  | { kind: "failed"; message: string };

function defaultLabel(listed: AgentModels["models"]): string {
  const alias = listed?.find((model) => model.id === DEFAULT_MODEL);

  if (alias) {
    return alias.label;
  }

  const agentPick = listed?.find((model) => model.is_default);

  return agentPick ? `Default (${agentPick.label})` : "Default";
}

const squash = (text: string): string => text.toLowerCase().replace(/[^a-z0-9]/g, "");

/* an alias the label already spells out is not worth a second line */
export function idAddsInfo(label: string, id: string): boolean {
  return !squash(label).startsWith(squash(id));
}

/* default first; the chat's own model never disappears */
export function modelChoices(list: ModelList, current: string): ModelChoice[] {
  const listed = list.kind === "listed" ? list.agent.models : null;
  const choices: ModelChoice[] = [{ id: DEFAULT_MODEL, label: defaultLabel(listed), hint: null }];

  for (const model of listed ?? []) {
    if (model.id !== DEFAULT_MODEL && !choices.some((choice) => choice.id === model.id)) {
      choices.push({
        id: model.id,
        label: model.label,
        hint: idAddsInfo(model.label, model.id) ? model.id : null,
      });
    }
  }

  if (!choices.some((choice) => choice.id === current)) {
    choices.push({ id: current, label: current, hint: "custom" });
  }

  return choices;
}

export function modelLabel(choices: readonly ModelChoice[], current: string): string {
  return choices.find((choice) => choice.id === current)?.label ?? current;
}

/* the chip names the model Default runs, else says so */
export function chipLabel(
  list: ModelList,
  choices: readonly ModelChoice[],
  current: string,
): string {
  if (current !== DEFAULT_MODEL) {
    return modelLabel(choices, current);
  }

  const models = list.kind === "listed" ? (list.agent.models ?? []) : [];
  const pick = models.find((model) => model.is_default && model.id !== DEFAULT_MODEL);

  return pick?.label ?? "Default model";
}

/* why the list is short; null: complete */
export function listNote(list: ModelList): string | null {
  switch (list.kind) {
    case "loading": {
      return "Loading models…";
    }
    case "failed": {
      return `Models unavailable: ${list.message}`;
    }
    case "listed": {
      return list.agent.problem;
    }
  }
}

/* raw value: callers trim typed input first */
export function modelIdProblem(id: string): string | null {
  if (id === "") {
    return "Type a model id.";
  }

  if (id.length > MAX_MODEL_LENGTH) {
    return `Model ids are at most ${MAX_MODEL_LENGTH} characters.`;
  }

  if (id.startsWith("-")) {
    return "A model id can't start with -.";
  }

  if (!MODEL_ID.test(id)) {
    return "Use only letters, digits and . _ : / @ [ ] -";
  }

  return null;
}
