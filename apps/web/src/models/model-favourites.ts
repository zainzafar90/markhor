import type { Harness } from "../contract/agent/harness-contract.ts";
import type {
  ModelFavourite,
  SetModelFavourite,
} from "../contract/agent/model-favourites-contract.ts";
import { DEFAULT_MODEL, type ModelChoice } from "./model-choices.ts";

function same(one: ModelFavourite, two: ModelFavourite): boolean {
  return one.harness === two.harness && one.model === two.model;
}

/* desired state: applying twice changes nothing */
export function withFavourite(
  list: readonly ModelFavourite[],
  change: SetModelFavourite,
): ModelFavourite[] {
  const target = { harness: change.harness, model: change.model };
  const kept = list.filter((each) => !same(each, target));

  if (!change.favourite) {
    return kept;
  }

  return kept.length === list.length ? [...list, target] : [...list];
}

export function isFavourite(
  list: readonly ModelFavourite[],
  harness: Harness,
  model: string,
): boolean {
  return list.some((each) => same(each, { harness, model }));
}

/* the default alias is not a model to star */
export function canStar(model: string): boolean {
  return model !== DEFAULT_MODEL;
}

/* this agent's favourites first, unlisted ones included; order otherwise kept */
export function favouritesFirst(
  choices: readonly ModelChoice[],
  list: readonly ModelFavourite[],
  harness: Harness,
): ModelChoice[] {
  const starred = (choice: ModelChoice): boolean => isFavourite(list, harness, choice.id);
  const unlisted = list
    .filter(
      (each) => each.harness === harness && !choices.some((choice) => choice.id === each.model),
    )
    .map((each): ModelChoice => ({ id: each.model, label: each.model, hint: null }));

  return [...choices.filter(starred), ...unlisted, ...choices.filter((choice) => !starred(choice))];
}

/* only the newest reply may replace the list */
export function createInflight(): { start(): void; settle(): boolean } {
  let open = 0;

  return {
    start() {
      open += 1;
    },
    settle() {
      open -= 1;
      return open === 0;
    },
  };
}
