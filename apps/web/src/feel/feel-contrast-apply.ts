import { BUILT_IN_THEMES } from "../theme/theme-builtins.ts";
import type { AppliedTheme, ThemeTarget } from "../theme/theme-choice.ts";
import type { Theme, ThemeScheme } from "../theme/theme-roles.ts";
import { adjustContrast } from "./feel-contrast-adjust.ts";
import { contrastLevel } from "./feel-contrast-setting.ts";

const DARK_QUERY = "(prefers-color-scheme: dark)";

function systemScheme(): ThemeScheme {
  return typeof window !== "undefined" && window.matchMedia(DARK_QUERY).matches ? "dark" : "light";
}

function themeOf(applied: AppliedTheme): Theme | null {
  switch (applied.kind) {
    case "named": {
      return applied.theme;
    }
    case "built-in":
    case "system": {
      const scheme = applied.kind === "system" ? systemScheme() : applied.scheme;

      return BUILT_IN_THEMES.find((theme) => theme.scheme === scheme) ?? null;
    }
    case "missing": {
      return null;
    }
  }
}

/* after the theme's own roles; 100% sets nothing */
export function applyContrast(target: ThemeTarget, applied: AppliedTheme): void {
  const theme = themeOf(applied);

  if (theme === null) {
    return;
  }

  for (const [role, value] of Object.entries(
    adjustContrast(theme.colors, theme.scheme, contrastLevel()),
  )) {
    target.style.setProperty(`--${role}`, value);
  }
}

/* system theme flips with the device; inline roles must follow */
export function watchSchemeForContrast(reapply: () => void): void {
  window.matchMedia(DARK_QUERY).addEventListener("change", reapply);
}
