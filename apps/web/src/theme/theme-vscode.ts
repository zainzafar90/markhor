import { contrastFailures } from "./theme-contrast.ts";
import { parseJsonc } from "./theme-jsonc.ts";
import { flattenOver, normalizeHex } from "./theme-mix.ts";
import { THEME_ROLES, type Theme, type ThemeRole, type ThemeScheme } from "./theme-roles.ts";
import { ALPHA_ROLES, scopeRole, semanticRole, VSCODE_KEYS } from "./theme-vscode-keys.ts";
import { closestTheme, schemeOfBackground, themeSlug } from "./theme-vscode-fallback.ts";

export const MAX_THEME_BYTES = 1024 * 1024;

const MAX_WARNINGS = 12;

export type ThemeImport = {
  theme: Theme;
  fallback: Theme;
  mapped: number;
  warnings: readonly string[];
};

export type ImportResult = ({ kind: "ok" } & ThemeImport) | { kind: "invalid"; message: string };

type Json = Record<string, unknown>;

function isJson(value: unknown): value is Json {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function readColors(raw: Json, warnings: string[]): Map<string, string> {
  const colors = new Map<string, string>();

  if (!isJson(raw.colors)) {
    return colors;
  }

  for (const [key, value] of Object.entries(raw.colors)) {
    const hex = typeof value === "string" ? normalizeHex(value) : null;

    if (hex) {
      colors.set(key, hex);
    } else if (value !== null) {
      warnings.push(`Ignored ${key.slice(0, 60)}: not a hex colour`);
    }
  }

  return colors;
}

function detectScheme(raw: Json, colors: Map<string, string>): ThemeScheme {
  const kind = typeof raw.type === "string" ? raw.type.toLowerCase() : "";

  if (kind === "light" || kind === "hc-light") {
    return "light";
  }

  if (kind === "dark" || kind === "hc-black") {
    return "dark";
  }

  const bg = colors.get("editor.background");

  return bg ? schemeOfBackground(bg) : "dark";
}

function mapRoles(colors: Map<string, string>, fallback: Theme) {
  const out: Record<ThemeRole, string> = { ...fallback.colors };
  let mapped = 0;

  for (const role of THEME_ROLES) {
    const key = VSCODE_KEYS[role]?.find((each) => colors.has(each));
    const value = key === undefined ? undefined : colors.get(key);

    if (value === undefined) {
      continue;
    }

    const ground = role === "bg" ? fallback.colors.bg : out.bg;

    out[role] = ALPHA_ROLES.has(role) ? value : flattenOver(value, ground);
    mapped += 1;
  }

  return { colors: out, mapped };
}

function scopesOf(rule: Json): string[] {
  if (typeof rule.scope === "string") {
    return rule.scope.split(",").map((scope) => scope.trim());
  }

  return Array.isArray(rule.scope) ? rule.scope.filter((each) => typeof each === "string") : [];
}

function foregroundOf(style: unknown): string | null {
  const value = isJson(style) ? style.foreground : style;

  return typeof value === "string" ? normalizeHex(value) : null;
}

/* later rules win, as in VS Code */
function mapSyntax(raw: Json, out: Record<ThemeRole, string>, warnings: string[]): number {
  let mapped = 0;
  const set = (role: ThemeRole | null, hex: string | null): void => {
    if (role && hex) {
      out[role] = flattenOver(hex, out["code-bg"]);
      mapped += 1;
    }
  };

  if (typeof raw.tokenColors === "string") {
    warnings.push("tokenColors points at another file, which was not read");
  }

  for (const rule of Array.isArray(raw.tokenColors) ? raw.tokenColors : []) {
    if (isJson(rule)) {
      scopesOf(rule).forEach((scope) => set(scopeRole(scope), foregroundOf(rule.settings)));
    }
  }

  for (const [selector, style] of Object.entries(
    isJson(raw.semanticTokenColors) ? raw.semanticTokenColors : {},
  )) {
    set(semanticRole(selector), foregroundOf(style));
  }

  return mapped;
}

function themeLabel(raw: Json, fileName: string | null): string {
  const named =
    typeof raw.name === "string" ? raw.name : (fileName ?? "").replace(/\.jsonc?$/i, "");
  const printable = [...named].filter((char) => char >= " " && char !== "\u007f").join("");
  const clean = printable.trim().slice(0, 60);

  return clean === "" ? "Imported theme" : clean;
}

function contrastWarnings(theme: Theme): string[] {
  return contrastFailures(theme.colors).map(
    (each) => `${each.fg} on ${each.bg} is ${each.ratio.toFixed(2)}:1; needs ${each.minimum}:1`,
  );
}

/* contrast problems warn; they never block */
export function importVsCodeTheme(
  source: string,
  fileName: string | null,
  candidates: readonly Theme[],
): ImportResult {
  if (new TextEncoder().encode(source).length > MAX_THEME_BYTES) {
    return { kind: "invalid", message: "The theme is over 1 MB." };
  }

  const parsed = parseJsonc(source);

  if (parsed.kind === "invalid") {
    return parsed;
  }

  if (!isJson(parsed.value)) {
    return { kind: "invalid", message: "A VS Code theme is a JSON object." };
  }

  const raw = parsed.value;
  const warnings: string[] = [];
  const colors = readColors(raw, warnings);

  if (typeof raw.include === "string") {
    warnings.push(`include "${raw.include.slice(0, 80)}" was not read`);
  }

  const scheme = detectScheme(raw, colors);
  const fallback = closestTheme(scheme, colors.get("editor.background") ?? null, candidates);
  const roles = mapRoles(colors, fallback);
  const syntax = mapSyntax(raw, roles.colors, warnings);

  if (roles.mapped + syntax === 0) {
    return { kind: "invalid", message: "No colours or tokenColors this theme could use." };
  }

  const label = themeLabel(raw, fileName);
  const theme: Theme = { name: themeSlug(label), label, scheme, colors: roles.colors };
  const all = [...warnings, ...contrastWarnings(theme)];
  const shown =
    all.length > MAX_WARNINGS
      ? [...all.slice(0, MAX_WARNINGS), `…and ${all.length - MAX_WARNINGS} more`]
      : all;

  return { kind: "ok", theme, fallback, mapped: roles.mapped + syntax, warnings: shown };
}
