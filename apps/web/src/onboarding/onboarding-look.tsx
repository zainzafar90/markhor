import { useMemo, type ReactElement } from "react";

import { setRoundness, useRoundnessState } from "../theme/roundness-store.ts";
import { featuredThemes } from "../theme/theme-named.ts";
import { themeStore } from "../theme/theme-store.ts";
import { useThemeState } from "../theme/use-theme-choice.ts";
import {
  choiceKey,
  chosenIndex,
  ROUNDNESS_OPTIONS,
  themeOptions,
  type ThemeOption,
} from "./onboarding-look-model.ts";
import { RoundnessSwatch, ThemeSwatch } from "./onboarding-look-swatch.tsx";
import { OptionGrid, type GridOption } from "./onboarding-option-grid.tsx";

function useThemeOptions(): { options: readonly ThemeOption[]; grid: readonly GridOption[] } {
  return useMemo(() => {
    const options = themeOptions(featuredThemes());
    const grid = options.map<GridOption>((option) => ({
      key: option.key,
      label: option.label,
      sub: option.sub,
      graphic: <ThemeSwatch shows={option.shows} />,
    }));

    return { options, grid };
  }, []);
}

const ROUNDNESS_GRID: readonly GridOption[] = ROUNDNESS_OPTIONS.map((option) => ({
  key: option.value,
  label: option.label,
  sub: option.sub,
  graphic: <RoundnessSwatch value={option.value} />,
}));

/* applied and saved on click, before Continue */
export function OnboardingLook(): ReactElement {
  const state = useThemeState();
  const roundness = useRoundnessState();
  const { options, grid } = useThemeOptions();

  return (
    <>
      <p className="onboarding-label">Theme</p>
      <OptionGrid
        label="Theme"
        options={grid}
        chosen={chosenIndex(options, choiceKey(state.choice))}
        columns={5}
        onPick={(index) => {
          const pick = options[index];

          if (pick) {
            themeStore.choose(pick.choice);
          }
        }}
      />
      <p className="onboarding-label">Roundness</p>
      <OptionGrid
        label="Roundness"
        options={ROUNDNESS_GRID}
        chosen={ROUNDNESS_OPTIONS.findIndex((option) => option.value === roundness.value)}
        columns={3}
        onPick={(index) => {
          const pick = ROUNDNESS_OPTIONS[index];

          if (pick) {
            setRoundness(pick.value);
          }
        }}
      />
      <p className="onboarding-hint">
        <span className="kbd">←</span>
        <span className="kbd">→</span> to move, <span className="kbd">↵</span> to keep it.
      </p>
      {(state.unsaved || roundness.unsaved) && (
        <p className="onboarding-note">
          This device would not save the look; it lasts until reload.
        </p>
      )}
    </>
  );
}
