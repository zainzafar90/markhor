import { readCustomTheme } from "../theme-custom.ts";
import type { Theme } from "../theme-roles.ts";
import { themeSlug } from "../theme-vscode-fallback.ts";

export const THEME_FILE_FORMAT = "markhor-theme";

export const MAX_THEME_FILE_BYTES = 64 * 1024;

export type ThemeFileResult = { kind: "ok"; theme: Theme } | { kind: "invalid"; message: string };

const invalid = (message: string): ThemeFileResult => ({ kind: "invalid", message });

export function exportThemeFile(theme: Theme): string {
  const { label, scheme, colors } = theme;

  return `${JSON.stringify({ format: THEME_FILE_FORMAT, version: 1, label, scheme, colors }, null, 2)}\n`;
}

export function exportFileName(theme: Theme): string {
  return `${themeSlug(theme.label).replace(/^custom-/, "")}.markhor-theme.json`;
}

/* file is untrusted; roles must be hex */
export function parseThemeFile(text: string): ThemeFileResult {
  if (text.length > MAX_THEME_FILE_BYTES) {
    return invalid("That file is too large to be a theme.");
  }

  let value: unknown;

  try {
    value = JSON.parse(text);
  } catch {
    return invalid("That file is not valid JSON.");
  }

  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    return invalid("That file is not a Markhor theme.");
  }

  const file = value as Record<string, unknown>;

  if (file.format !== THEME_FILE_FORMAT || file.version !== 1) {
    return invalid("That file is not a Markhor theme.");
  }

  const label = typeof file.label === "string" ? file.label.trim() : "";
  const theme = readCustomTheme({ ...file, label, name: themeSlug(label) });

  return theme
    ? { kind: "ok", theme }
    : invalid(
        "The theme needs a short name, a light or dark scheme and a hex colour for every role.",
      );
}
