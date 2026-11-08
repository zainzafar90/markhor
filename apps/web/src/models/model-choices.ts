import type { AgentModels } from "../contract/agent/model-list-contract.ts";

/* the server passes no model flag for this */
export const DEFAULT_MODEL = "default";

const MAX_MODEL_LENGTH = 128;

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

/* skip ids the label already spells out */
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

/* "claude-opus-5-5-20261001" reads "Opus 5.5" */
export function runModelName(id: string): string {
  const words = id
    .replace(/^claude-/, "")
    .replace(/-\d{8}$/, "")
    .split("-");
  const name = words.filter((word) => !/^\d+$/.test(word));
  const version = words.filter((word) => /^\d+$/.test(word)).join(".");

  return [...name.map((word) => `${word.charAt(0).toUpperCase()}${word.slice(1)}`), version]
    .filter((part) => part !== "")
    .join(" ");
}

/* list names Default, else last-run model */
export function chipLabel(
  list: ModelList,
  choices: readonly ModelChoice[],
  current: string,
  ran: string | null = null,
): string {
  if (current !== DEFAULT_MODEL) {
    return modelLabel(choices, current);
  }

  const models = list.kind === "listed" ? (list.agent.models ?? []) : [];
  const pick = models.find((model) => model.is_default && model.id !== DEFAULT_MODEL);

  return pick?.label ?? (ran === null ? "Default" : runModelName(ran));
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

/* null: unlisted, loading or not said */
export function imageInput(list: ModelList, current: string): boolean | null {
  const models = list.kind === "listed" ? (list.agent.models ?? []) : [];
  const found =
    current === DEFAULT_MODEL
      ? models.find((model) => model.is_default && model.id !== DEFAULT_MODEL)
      : models.find((model) => model.id === current);

  return found?.accepts_images ?? null;
}
