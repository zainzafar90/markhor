import { useMemo, type ReactElement } from "react";

import { featuredThemes } from "../theme/theme-named.ts";
import { themeStore } from "../theme/theme-store.ts";
import { useThemeState } from "../theme/use-theme-choice.ts";
import { choiceKey, lookOptions } from "./onboarding-look-model.ts";
import { SetupRow } from "./onboarding-row.tsx";

/* applied and saved on click */
export function OnboardingLookRow(): ReactElement {
  const state = useThemeState();
  const options = useMemo(() => lookOptions(featuredThemes()), []);
  const chosen = choiceKey(state.choice);

  return (
    <SetupRow
      label="Look"
      note={state.unsaved ? "This device would not save it; it lasts until reload" : null}
    >
      <span className="setup-choice" role="group" aria-label="Look">
        {options.map((option) => (
          <button
            key={option.key}
            type="button"
            className="setup-chip"
            aria-pressed={option.key === chosen}
            data-chosen={option.key === chosen}
            onClick={() => themeStore.choose(option.choice)}
          >
            {option.label}
          </button>
        ))}
      </span>
    </SetupRow>
  );
}
