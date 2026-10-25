import { DARK_THEME, LIGHT_THEME } from "./theme-builtins.ts";
import { contrastRatio, parseHex } from "./theme-contrast.ts";
import type { Theme, ThemeScheme } from "./theme-roles.ts";

export function schemeOfBackground(bg: string): ThemeScheme {
  return (contrastRatio("#000000", bg) ?? 0) > (contrastRatio("#ffffff", bg) ?? 0)
    ? "light"
    : "dark";
}

function distance(one: string, two: string): number {
  const left = parseHex(one) ?? [0, 0, 0];
  const right = parseHex(two) ?? [0, 0, 0];

  return left.reduce((sum, value, at) => sum + (value - (right[at] ?? 0)) ** 2, 0);
}

/* the same-scheme built-in whose ground is nearest */
export function closestTheme(
  scheme: ThemeScheme,
  bg: string | null,
  candidates: readonly Theme[],
): Theme {
  const same = candidates.filter((theme) => theme.scheme === scheme);
  const base = scheme === "light" ? LIGHT_THEME : DARK_THEME;

  if (bg === null) {
    return same[0] ?? base;
  }

  return same.reduce(
    (best, theme) => (distance(theme.colors.bg, bg) < distance(best.colors.bg, bg) ? theme : best),
    same[0] ?? base,
  );
}

export function themeSlug(label: string): string {
  const slug = label
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-|-$/g, "");

  return `custom-${slug === "" ? "theme" : slug}`;
}
