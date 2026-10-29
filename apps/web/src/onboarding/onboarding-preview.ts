import { DARK_THEME, LIGHT_THEME } from "../theme/theme-builtins.ts";
import type { Theme } from "../theme/theme-roles.ts";

export type PreviewKind = "system" | "light" | "dark";

/* a faint sidebar strip then the ground, as the real layout reads */
export function themePreview(theme: Theme): string {
  return strip(theme);
}

function strip(theme: Theme): string {
  const { bg, "bg-sidebar": sidebar } = theme.colors;

  return `linear-gradient(90deg, ${sidebar} 28%, ${bg} 28%)`;
}

export function previewBackground(kind: PreviewKind): string {
  if (kind === "light") {
    return strip(LIGHT_THEME);
  }

  if (kind === "dark") {
    return strip(DARK_THEME);
  }

  return `linear-gradient(135deg, ${LIGHT_THEME.colors.bg} 50%, ${DARK_THEME.colors.bg} 50%)`;
}
