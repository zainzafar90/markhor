import { Fragment, type ReactElement } from "react";

import { CheckIcon, CloseIcon } from "../art/icon.tsx";
import { themeFamily, type ThemeFamily } from "./family/theme-family.ts";
import { themeSections } from "./family/theme-list-sections.ts";
import { clickPoint, revealTheme } from "./theme-reveal.ts";
import type { Theme } from "./theme-roles.ts";
import { themeStore, type ThemeState } from "./theme-store.ts";
import { useNamedThemeLoad } from "./use-named-themes.ts";

export function ThemeSwatch(props: { theme: Theme }): ReactElement {
  const { colors } = props.theme;

  return (
    <span className="theme-swatch" aria-hidden="true" style={{ background: colors.bg }}>
      <span className="theme-swatch-text" style={{ color: colors.text }}>
        Aa
      </span>
      <span className="theme-swatch-dot" style={{ background: colors["accent-tint"] }} />
    </span>
  );
}

function ThemeRow(props: {
  theme: Theme;
  chosen: boolean;
  custom: boolean;
  hint?: string;
  wide?: boolean;
}): ReactElement {
  const { theme } = props;

  return (
    <li className="theme-row" data-wide={props.wide || undefined}>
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
        {props.hint && <span className="theme-option-hint">{props.hint}</span>}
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

const SKELETON_ROWS = ["52%", "38%", "60%", "44%", "56%", "40%"];

/* holds the settled list's height */
function ThemeListSkeleton(): ReactElement {
  return (
    <ul className="theme-list theme-list-loading" aria-busy="true" aria-label="Loading themes">
      {SKELETON_ROWS.map((width) => (
        <li key={width} className="theme-row theme-skeleton" aria-hidden="true">
          <span style={{ width }} />
        </li>
      ))}
    </ul>
  );
}

function matchesTheme(theme: Theme, query: string, family: ThemeFamily | null): boolean {
  const needle = query.trim().toLowerCase();
  const textMatch =
    needle === "" || theme.label.toLowerCase().includes(needle) || theme.scheme.includes(needle);

  return textMatch && (family === null || themeFamily(theme) === family);
}

/* query narrows both lists */
export function ThemeList(props: {
  state: ThemeState;
  query: string;
  family?: ThemeFamily | null;
}): ReactElement {
  const { choice, custom, published } = props.state;
  const { themes: named, settled } = useNamedThemeLoad();
  const family = props.family ?? null;
  const chosen = choice.kind === "named" ? choice.name : null;
  const shownNamed = named.filter((theme) => matchesTheme(theme, props.query, family));
  const shownCustom = custom.filter((theme) => matchesTheme(theme, props.query, family));
  const shownShared = published && matchesTheme(published, props.query, family) ? [published] : [];

  const grouped = family === null && props.query.trim() === "";
  const renderNamed = (theme: Theme, hint?: string, wide?: boolean): ReactElement => (
    <ThemeRow
      key={theme.name}
      theme={theme}
      chosen={theme.name === chosen}
      custom={false}
      hint={hint}
      wide={wide}
    />
  );

  if (grouped && !settled) {
    return <ThemeListSkeleton />;
  }

  if (shownNamed.length + shownCustom.length + shownShared.length === 0) {
    return <p className="modal-text">No theme matches.</p>;
  }

  return (
    <ul className="theme-list" aria-label="Named themes">
      {grouped
        ? themeSections(shownNamed, chosen).map((section) => (
            <Fragment key={section.title}>
              <li className="label theme-family-heading" role="presentation">
                {section.title}
              </li>
              {section.rows.map((row) =>
                renderNamed(row.theme, row.hint, section.title === "Current"),
              )}
            </Fragment>
          ))
        : shownNamed.map((theme) => renderNamed(theme))}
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
