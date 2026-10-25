import type { Harness } from "../contract/harness-contract.ts";
import type { ModelFavourite, SetModelFavourite } from "../contract/model-favourites-contract.ts";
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

/* this agent's favourites first; order otherwise kept */
export function favouritesFirst(
  choices: readonly ModelChoice[],
  list: readonly ModelFavourite[],
  harness: Harness,
): ModelChoice[] {
  const starred = (choice: ModelChoice): boolean => isFavourite(list, harness, choice.id);

  return [...choices.filter(starred), ...choices.filter((choice) => !starred(choice))];
}
