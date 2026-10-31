import type { Harness } from "../contract/agent/harness-contract.ts";
import type { ModelFavourite } from "../contract/agent/model-favourites-contract.ts";
import type { MenuItem } from "../ui/menu.tsx";
import type { ModelChoice } from "./model-choices.ts";
import { canStar, favouritesFirst, isFavourite } from "./model-favourites.ts";

export type ModelMenuInput = {
  harness: Harness;
  choices: readonly ModelChoice[];
  shown: string;
  favourites: readonly ModelFavourite[];
  choose(model: string): void;
  star(model: string, favourite: boolean): void;
};

const MODEL_PREFIX = "model:";

/* null for compare and note rows */
export function menuItemModel(item: MenuItem): string | null {
  return item.id.startsWith(MODEL_PREFIX) ? item.id.slice(MODEL_PREFIX.length) : null;
}

/* favourites first, each starrable row with a toggle */
export function modelMenuItems(input: ModelMenuInput): MenuItem[] {
  return favouritesFirst(input.choices, input.favourites, input.harness).map((choice) => {
    const starred = isFavourite(input.favourites, input.harness, choice.id);
    const item: MenuItem = {
      id: `${MODEL_PREFIX}${choice.id}`,
      label: choice.label,
      hint: choice.hint ?? undefined,
      checked: choice.id === input.shown,
      run: () => input.choose(choice.id),
    };

    if (!canStar(choice.id)) {
      return item;
    }

    return {
      ...item,
      toggle: {
        label: starred ? `Unfavourite ${choice.label}` : `Favourite ${choice.label}`,
        pressed: starred,
        run: () => input.star(choice.id, !starred),
      },
    };
  });
}
