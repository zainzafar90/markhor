import { useMemo, type ReactElement } from "react";

import { previewBackground, themePreview } from "./onboarding-preview.ts";
import { RoundnessPicker } from "../theme/roundness-picker.tsx";
import { featuredThemes } from "../theme/theme-named.ts";
import { themeStore } from "../theme/theme-store.ts";
import { useThemeState } from "../theme/use-theme-choice.ts";

const MODES = [
  { kind: "system", label: "System" },
  { kind: "light", label: "Paper" },
  { kind: "dark", label: "Night" },
] as const;

/* applied and saved on click, before Continue */
export function OnboardingLook(): ReactElement {
  const state = useThemeState();
  const named = useMemo(() => featuredThemes(), []);
  const chosen = state.choice.kind === "named" ? state.choice.name : null;

  return (
    <>
      <div className="onboarding-cards onboarding-looks" role="group" aria-label="Look">
        {MODES.map((mode) => (
          <button
            key={mode.kind}
            type="button"
            className="onboarding-card"
            data-mode={mode.kind}
            aria-pressed={state.choice.kind === mode.kind}
            onClick={() => themeStore.choose({ kind: mode.kind })}
          >
            <span
              className="onboarding-preview"
              aria-hidden="true"
              style={{ background: previewBackground(mode.kind) }}
            />
            <span className="onboarding-card-label">{mode.label}</span>
          </button>
        ))}
        {named.map((theme) => (
          <button
            key={theme.name}
            type="button"
            className="onboarding-card"
            aria-pressed={chosen === theme.name}
            onClick={() => themeStore.choose({ kind: "named", name: theme.name })}
          >
            <span
              className="onboarding-preview"
              aria-hidden="true"
              style={{ background: themePreview(theme) }}
            />
            <span className="onboarding-card-label">{theme.label}</span>
          </button>
        ))}
      </div>
      <div className="onboarding-roundness">
        <RoundnessPicker />
      </div>
      {state.unsaved && (
        <p className="onboarding-note">
          This device would not save the look; it lasts until reload.
        </p>
      )}
    </>
  );
}
