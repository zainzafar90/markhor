import { LIGHT_THEME } from "./theme-builtins.ts";
import type { ThemeStorage } from "./theme-choice.ts";
import { flattenOver, normalizeHex } from "./theme-mix.ts";
import { THEME_ROLES, type Theme, type ThemeColors, type ThemeRole } from "./theme-roles.ts";

export const CUSTOM_THEMES_KEY = "markhor.custom-themes";

export const MAX_CUSTOM_THEMES = 24;

export type CustomSave =
  | { kind: "saved"; themes: readonly Theme[]; theme: Theme }
  | { kind: "full" }
  | { kind: "not-saved" };

type Json = Record<string, unknown>;

function isJson(value: unknown): value is Json {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function readColors(value: unknown): ThemeColors | null {
  if (!isJson(value)) {
    return null;
  }

  const colors: Record<ThemeRole, string> = { ...LIGHT_THEME.colors };

  for (const role of THEME_ROLES) {
    const raw = value[role];
    const hex = typeof raw === "string" ? normalizeHex(raw) : null;

    if (!hex) {
      return null;
    }

    colors[role] = hex;
  }

  return colors;
}

/* stored data is untrusted; roles must be hex */
export function readCustomTheme(value: unknown): Theme | null {
  if (!isJson(value)) {
    return null;
  }

  const { name, label, scheme } = value;
  const colors = readColors(value.colors);
  const validName = typeof name === "string" && /^custom-[a-z0-9-]{1,80}$/.test(name);
  const validLabel = typeof label === "string" && label.length > 0 && label.length <= 60;

  if (!validName || !validLabel || (scheme !== "light" && scheme !== "dark") || !colors) {
    return null;
  }

  /* the edge fade paints bg; it must be opaque */
  const solid = {
    ...colors,
    bg: flattenOver(colors.bg, scheme === "light" ? "#ffffff" : "#000000"),
  };

  return { name, label, scheme, colors: solid };
}

export function parseCustomThemes(raw: string | null): Theme[] {
  if (raw === null) {
    return [];
  }

  try {
    const value: unknown = JSON.parse(raw);
    const list = Array.isArray(value) ? value : [];
    const themes = list.map(readCustomTheme).filter((theme) => theme !== null);

    if (themes.length !== list.length) {
      console.warn(`theme: dropped ${list.length - themes.length} unreadable custom themes`);
    }

    return themes.slice(0, MAX_CUSTOM_THEMES);
  } catch (error) {
    console.warn("theme: custom themes are not valid JSON", error);
    return [];
  }
}

export function readCustomThemes(storage: ThemeStorage | null): Theme[] {
  try {
    return parseCustomThemes(storage?.getItem(CUSTOM_THEMES_KEY) ?? null);
  } catch (error) {
    console.warn("theme: could not read custom themes", error);
    return [];
  }
}

function writeAll(storage: ThemeStorage | null, themes: readonly Theme[]): boolean {
  try {
    storage?.setItem(CUSTOM_THEMES_KEY, JSON.stringify(themes));
    return storage !== null;
  } catch (error) {
    console.warn("theme: could not save custom themes", error);
    return false;
  }
}

/* lossy slug; new labels never reuse ids */
function storedName(current: readonly Theme[], theme: Theme): string {
  const same = current.find((each) => each.label === theme.label);

  if (same) {
    return same.name;
  }

  const names = new Set(current.map((each) => each.name));
  let name = theme.name;

  for (let suffix = 2; names.has(name); suffix += 1) {
    name = `${theme.name}-${suffix}`;
  }

  return name;
}

/* same label replaces; a full list refuses */
export function saveCustomTheme(
  storage: ThemeStorage | null,
  current: readonly Theme[],
  imported: Theme,
): CustomSave {
  const theme = { ...imported, name: storedName(current, imported) };
  const others = current.filter((each) => each.name !== theme.name);

  if (others.length >= MAX_CUSTOM_THEMES) {
    return { kind: "full" };
  }

  const themes = [...others, theme];

  return writeAll(storage, themes) ? { kind: "saved", themes, theme } : { kind: "not-saved" };
}

export function removeCustomTheme(
  storage: ThemeStorage | null,
  current: readonly Theme[],
  name: string,
): readonly Theme[] | null {
  const themes = current.filter((each) => each.name !== name);

  return writeAll(storage, themes) ? themes : null;
}
