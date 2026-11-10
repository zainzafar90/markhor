import type { ReactElement } from "react";

import { CheckIcon, CloseIcon } from "../art/icon.tsx";
import { clickPoint, revealTheme } from "./theme-reveal.ts";
import type { Theme } from "./theme-roles.ts";
import { themeStore, type ThemeState } from "./theme-store.ts";
import { useNamedThemes } from "./use-named-themes.ts";

export function ThemeSwatch(props: { theme: Theme }): ReactElement {
  const { colors } = props.theme;

  return (
    <span
      className="theme-swatch"
      aria-hidden="true"
      style={{
        background: `linear-gradient(135deg, ${colors.bg} 50%, ${colors["accent-tint"]} 50%)`,
      }}
    />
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
        onClick={(event) =>
          revealTheme(
            () => themeStore.choose({ kind: "named", name: theme.name }),
            clickPoint(event),
          )
        }
      >
        <ThemeSwatch theme={theme} />
        <span className="theme-option-label">{theme.label}</span>
        {props.chosen && <CheckIcon size={16} />}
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

function matchesTheme(theme: Theme, query: string): boolean {
  const needle = query.trim().toLowerCase();

  return (
    needle === "" || theme.label.toLowerCase().includes(needle) || theme.scheme.includes(needle)
  );
}

/* query narrows both lists */
export function ThemeList(props: { state: ThemeState; query: string }): ReactElement {
  const { choice, custom, published } = props.state;
  const named = useNamedThemes();
  const chosen = choice.kind === "named" ? choice.name : null;
  const shownNamed = named.filter((theme) => matchesTheme(theme, props.query));
  const shownCustom = custom.filter((theme) => matchesTheme(theme, props.query));
  const shownShared = published && matchesTheme(published, props.query) ? [published] : [];

  if (shownNamed.length + shownCustom.length + shownShared.length === 0) {
    return <p className="modal-text">No theme matches "{props.query}".</p>;
  }

  return (
    <ul className="theme-list" aria-label="Named themes">
      {shownNamed.map((theme) => (
        <ThemeRow key={theme.name} theme={theme} chosen={theme.name === chosen} custom={false} />
      ))}
      {shownShared.map((theme) => (
        <ThemeRow
          key={theme.name}
          theme={{ ...theme, label: `${theme.label} (shared)` }}
          chosen={theme.name === chosen}
          custom={false}
        />
      ))}
      {shownCustom.map((theme) => (
        <ThemeRow key={theme.name} theme={theme} chosen={theme.name === chosen} custom />
      ))}
    </ul>
  );
}
