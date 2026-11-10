import { THEME_FILE_FORMAT, parseThemeFile } from "./editor/theme-file.ts";
import { THEME_ROLES, type Theme } from "./theme-roles.ts";
import {
  contrastWarnings,
  importVsCodeTheme,
  MAX_THEME_BYTES,
  type ImportResult,
} from "./theme-vscode.ts";

function fileFormat(source: string): { format: unknown; version: unknown } | null {
  try {
    const value: unknown = JSON.parse(source);

    return typeof value === "object" && value !== null && !Array.isArray(value)
      ? (value as { format: unknown; version: unknown })
      : null;
  } catch {
    return null;
  }
}

function nativeResult(source: string, version: unknown): ImportResult {
  if (version !== 1) {
    return {
      kind: "invalid",
      message: "This Markhor theme file is a version this app cannot read.",
    };
  }

  const parsed = parseThemeFile(source);

  if (parsed.kind === "invalid") {
    return parsed;
  }

  return {
    kind: "ok",
    theme: parsed.theme,
    fallback: parsed.theme,
    mapped: THEME_ROLES.length,
    warnings: contrastWarnings(parsed.theme),
  };
}

/* Markhor files import as they are; the rest read as VS Code */
export function importTheme(
  source: string,
  fileName: string | null,
  candidates: readonly Theme[],
): ImportResult {
  if (new TextEncoder().encode(source).length > MAX_THEME_BYTES) {
    return { kind: "invalid", message: "The theme is over 1 MB." };
  }

  const file = fileFormat(source);

  return file?.format === THEME_FILE_FORMAT
    ? nativeResult(source, file.version)
    : importVsCodeTheme(source, fileName, candidates);
}
