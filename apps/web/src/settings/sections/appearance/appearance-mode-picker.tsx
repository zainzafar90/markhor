import type { ReactElement } from "react";

import { CheckIcon } from "../../../ui/icons.tsx";
import { parseThemeChoice, serializeThemeChoice } from "../../../theme/theme-choice.ts";
import { revealTheme } from "../../../theme/theme-reveal.ts";
import type { Theme, ThemeScheme } from "../../../theme/theme-roles.ts";
import { themeStore } from "../../../theme/theme-store.ts";
import { namedThemes } from "../../../theme/theme-named.ts";
import { useNamedThemes } from "../../../theme/use-named-themes.ts";
import { useThemeState } from "../../../theme/use-theme-choice.ts";
import "./appearance-mode-picker.css";

type Mode = "system" | "light" | "dark";

const MODES: readonly { value: Mode; label: string }[] = [
  { value: "system", label: "System" },
  { value: "light", label: "Light" },
  { value: "dark", label: "Dark" },
];

function schemeTheme(scheme: ThemeScheme): Theme | undefined {
  return namedThemes().find((theme) => theme.scheme === scheme);
}

function Pane(props: { theme: Theme | undefined }): ReactElement {
  const colors = props.theme?.colors;

  return (
    <span
      className="mode-pane"
      style={{ background: colors?.["bg-sidebar"], color: colors?.["text-faint"] }}
    >
      <span className="mode-pane-bar" />
      <span
        className="mode-pane-card"
        style={{ background: colors?.["bg-raised"], borderColor: colors?.border }}
      />
      <span className="mode-pane-accent" style={{ background: colors?.["accent-tint"] }} />
    </span>
  );
}

function Preview(props: { mode: Mode }): ReactElement {
  if (props.mode === "system") {
    return (
      <span className="mode-preview mode-preview-split">
        <Pane theme={schemeTheme("light")} />
        <Pane theme={schemeTheme("dark")} />
      </span>
    );
  }

  return (
    <span className="mode-preview">
      <Pane theme={schemeTheme(props.mode)} />
    </span>
  );
}

export function ModePicker(): ReactElement {
  const state = useThemeState();
  const named = useNamedThemes();
  const { choice } = state;
  const chosen =
    choice.kind === "named"
      ? [...named, ...state.custom, ...(state.published ? [state.published] : [])].find(
          (theme) => theme.name === choice.name,
        )
      : null;
  const current = chosen?.scheme ?? serializeThemeChoice(choice);

  return (
    <div className="mode-picker" role="radiogroup" aria-label="Appearance">
      {MODES.map((mode) => (
        <label key={mode.value} className="mode-option">
          <input
            type="radio"
            name="appearance-mode"
            className="mode-input"
            value={mode.value}
            checked={current === mode.value}
            onChange={() => revealTheme(() => themeStore.choose(parseThemeChoice(mode.value)))}
          />
          <span className="mode-frame">
            <Preview mode={mode.value} />
            <span className="mode-tick" aria-hidden="true">
              <CheckIcon />
            </span>
          </span>
          <span className="mode-label">{mode.label}</span>
        </label>
      ))}
    </div>
  );
}
