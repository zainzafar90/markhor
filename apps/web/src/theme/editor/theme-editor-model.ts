import { DARK_THEME, LIGHT_THEME } from "../theme-builtins.ts";
import type { ThemeChoice } from "../theme-choice.ts";
import { contrastFailures } from "../theme-contrast.ts";
import { normalizeHex } from "../theme-mix.ts";
import { THEME_ROLES, type Theme, type ThemeColors, type ThemeRole } from "../theme-roles.ts";
import { schemeOfBackground, themeSlug } from "../theme-vscode-fallback.ts";

export type Draft = { readonly label: string; readonly colors: ThemeColors };

export const MAX_LABEL = 60;

const SHOWN_WARNINGS = 4;

export function draftFrom(theme: Theme): Draft {
  return { label: theme.label, colors: theme.colors };
}

/* the editor opens on the look the user is in */
export function startTheme(
  choice: ThemeChoice,
  all: readonly Theme[],
  prefersDark: boolean,
): Theme {
  if (choice.kind === "named") {
    const named = all.find((each) => each.name === choice.name);

    if (named) {
      return named;
    }
  }

  const dark = choice.kind === "dark" || (choice.kind !== "light" && prefersDark);

  return dark ? DARK_THEME : LIGHT_THEME;
}

/* a bad value leaves the draft unchanged */
export function setRole(draft: Draft, role: ThemeRole, value: string): Draft {
  const hex = normalizeHex(value);

  return hex ? { ...draft, colors: { ...draft.colors, [role]: hex } } : draft;
}

export function draftName(draft: Draft): string {
  return draft.label.trim().slice(0, MAX_LABEL);
}

export function draftTheme(draft: Draft): Theme {
  const label = draftName(draft);

  return {
    name: themeSlug(label),
    label,
    scheme: schemeOfBackground(draft.colors.bg),
    colors: draft.colors,
  };
}

/* native colour inputs hold #rrggbb only */
export function pickerValue(hex: string): string {
  return hex.slice(0, 7);
}

/* keeps the role's own alpha */
export function withAlpha(original: string, picked: string): string {
  return `${picked.slice(0, 7)}${original.slice(7)}`;
}

function roleLabel(role: ThemeRole): string {
  return role.replaceAll("-", " ");
}

export function contrastWarnings(colors: ThemeColors): string[] {
  const failures = contrastFailures(colors);
  const lines = failures
    .slice(0, SHOWN_WARNINGS)
    .map(
      (each) =>
        `${roleLabel(each.fg)} on ${roleLabel(each.bg)} is ${each.ratio.toFixed(1)}:1; it needs ${each.minimum}:1.`,
    );
  const more = failures.length - lines.length;

  return more > 0 ? [...lines, `${more} more pairs are too faint.`] : lines;
}

const GROUPS: readonly (readonly [string, RegExp])[] = [
  ["Backgrounds", /^bg/],
  ["Text and accent", /^(text|accent|focus|selection)/],
  ["Lines and overlays", /^(border|scrollbar|backdrop|shadow)/],
  ["Status tones", /^tone/],
  ["Code", /^(code|syntax)/],
];

export function roleGroups(): { title: string; roles: ThemeRole[] }[] {
  return GROUPS.map(([title, test]) => ({
    title,
    roles: THEME_ROLES.filter((role) => test.test(role)),
  }));
}

export { roleLabel };
