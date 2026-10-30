import { BUILT_IN_THEMES } from "./theme-builtins.ts";
import { THEME_ROLES, type Theme } from "./theme-roles.ts";

export type ThemeChoice =
  | { kind: "system" }
  | { kind: "light" }
  | { kind: "dark" }
  | { kind: "named"; name: string };

export type ThemeStorage = Pick<Storage, "getItem" | "setItem">;

/* one record; index.html boot script reads it */
export const THEME_STORAGE_KEY = "markhor.theme";

export const DEFAULT_THEME_NAME = "markhor";

const SYSTEM: ThemeChoice = { kind: "system" };
const DEFAULT: ThemeChoice = { kind: "named", name: DEFAULT_THEME_NAME };

export function parseThemeChoice(raw: string | null): ThemeChoice {
  /* nothing saved: a fresh device */
  if (raw === null || raw === "") {
    return DEFAULT;
  }

  if (raw === "system") {
    return SYSTEM;
  }

  if (raw === "light" || raw === "dark") {
    return { kind: raw };
  }

  if (raw.startsWith("named:") && raw.length > "named:".length) {
    return { kind: "named", name: raw.slice("named:".length) };
  }

  return SYSTEM;
}

export function serializeThemeChoice(choice: ThemeChoice): string {
  return choice.kind === "named" ? `named:${choice.name}` : choice.kind;
}

/* bare string predates the record */
export function parseSavedChoice(raw: string | null): ThemeChoice {
  if (raw === null || !raw.startsWith("{")) {
    return parseThemeChoice(raw);
  }

  const value: unknown = JSON.parse(raw);
  const isRecord = typeof value === "object" && value !== null && "choice" in value;

  if (!isRecord || typeof value.choice !== "string") {
    return SYSTEM;
  }

  return parseThemeChoice(value.choice);
}

/* storage can throw in private windows */
export function readThemeChoice(storage: ThemeStorage | null): ThemeChoice {
  try {
    return parseSavedChoice(storage?.getItem(THEME_STORAGE_KEY) ?? null);
  } catch (error) {
    console.warn("theme: could not read the saved choice", error);
    return DEFAULT;
  }
}

/* one write: choice and colours land together */
export function writeThemeChoice(
  storage: ThemeStorage | null,
  choice: ThemeChoice,
  theme: Theme | null = null,
): boolean {
  const vars = theme ? { name: theme.name, scheme: theme.scheme, colors: theme.colors } : null;

  try {
    storage?.setItem(
      THEME_STORAGE_KEY,
      JSON.stringify({ choice: serializeThemeChoice(choice), vars }),
    );
    return storage !== null;
  } catch (error) {
    console.warn("theme: could not save the choice", error);
    return false;
  }
}

export function deviceStorage(): ThemeStorage | null {
  try {
    return typeof localStorage === "undefined" ? null : localStorage;
  } catch {
    return null;
  }
}

export type ThemeTarget = {
  setAttribute(name: string, value: string): void;
  removeAttribute(name: string): void;
  style: Pick<CSSStyleDeclaration, "setProperty" | "removeProperty">;
};

export type AppliedTheme =
  | { kind: "system" }
  | { kind: "built-in"; scheme: "light" | "dark" }
  | { kind: "named"; theme: Theme }
  | { kind: "missing"; name: string };

function clearRoles(target: ThemeTarget): void {
  for (const role of THEME_ROLES) {
    target.style.removeProperty(`--${role}`);
  }
}

/* swaps root variables only; nothing re-renders */
export function applyThemeChoice(
  target: ThemeTarget,
  choice: ThemeChoice,
  installed: readonly Theme[] = BUILT_IN_THEMES,
): AppliedTheme {
  clearRoles(target);

  if (choice.kind === "light" || choice.kind === "dark") {
    target.setAttribute("data-theme", choice.kind);
    return { kind: "built-in", scheme: choice.kind };
  }

  const theme =
    choice.kind === "named" ? installed.find((each) => each.name === choice.name) : null;

  if (!theme) {
    target.removeAttribute("data-theme");
    return choice.kind === "named" ? { kind: "missing", name: choice.name } : { kind: "system" };
  }

  target.setAttribute("data-theme", theme.scheme);

  for (const role of THEME_ROLES) {
    target.style.setProperty(`--${role}`, theme.colors[role]);
  }

  return { kind: "named", theme };
}
