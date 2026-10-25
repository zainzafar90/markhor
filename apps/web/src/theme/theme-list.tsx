import { useMemo, type ReactElement } from "react";

import { CloseIcon } from "../art/icon.tsx";
import { namedThemes } from "./theme-named.ts";
import type { Theme } from "./theme-roles.ts";
import { themeStore, type ThemeState } from "./theme-store.ts";

export function ThemeSwatch(props: { theme: Theme }): ReactElement {
  const { colors } = props.theme;

  return (
    <span className="theme-swatch" aria-hidden="true" style={{ background: colors.bg }}>
      <span style={{ background: colors["bg-sidebar"] }} />
      <span style={{ background: colors["accent-tint"] }} />
      <span style={{ background: colors.text }} />
    </span>
  );
}

function ThemeRow(props: { theme: Theme; chosen: boolean; custom: boolean }): ReactElement {
  const { theme } = props;

  return (
    <li className="theme-row">
      <button
        type="button"
        className="theme-option"
        aria-pressed={props.chosen}
        onClick={() => themeStore.choose({ kind: "named", name: theme.name })}
      >
        <ThemeSwatch theme={theme} />
        <span className="theme-option-label">{theme.label}</span>
        <span className="theme-option-scheme">{props.custom ? "Imported" : theme.scheme}</span>
      </button>
      {props.custom && (
        <button
          type="button"
          className="icon-button"
          aria-label={`Delete ${theme.label}`}
          onClick={() => themeStore.removeCustom(theme.name)}
        >
          <CloseIcon size={14} />
        </button>
      )}
    </li>
  );
}

export function ThemeList(props: { state: ThemeState }): ReactElement {
  const { choice, custom } = props.state;
  const named = useMemo(() => namedThemes(), []);
  const chosen = choice.kind === "named" ? choice.name : null;

  return (
    <ul className="theme-list" aria-label="Named themes">
      {named.map((theme) => (
        <ThemeRow key={theme.name} theme={theme} chosen={theme.name === chosen} custom={false} />
      ))}
      {custom.map((theme) => (
        <ThemeRow key={theme.name} theme={theme} chosen={theme.name === chosen} custom />
      ))}
    </ul>
  );
}
