import { BUILT_IN_THEMES } from "./theme-builtins.ts";
import {
  applyThemeChoice,
  deviceStorage,
  readThemeChoice,
  writeThemeChoice,
  type AppliedTheme,
  type ThemeChoice,
  type ThemeStorage,
  type ThemeTarget,
} from "./theme-choice.ts";
import {
  readCustomThemes,
  removeCustomTheme,
  saveCustomTheme,
  type CustomSave,
} from "./theme-custom.ts";
import { namedThemes } from "./theme-named.ts";
import type { Theme } from "./theme-roles.ts";

/* read by the inline boot script in index.html */
export const THEME_VARS_KEY = "zenro.theme-vars";

export type ThemeState = {
  readonly choice: ThemeChoice;
  readonly custom: readonly Theme[];
  /* storage refused; the choice lasts this page only */
  readonly unsaved: boolean;
};

export type ThemeHost = { storage: ThemeStorage | null; root: ThemeTarget | null };

/* the app-lifetime owner; storage only persists it */
export type ThemeStore = {
  state(): ThemeState;
  subscribe(listener: () => void): () => void;
  themes(): readonly Theme[];
  applySaved(): void;
  choose(choice: ThemeChoice): void;
  preview(choice: ThemeChoice): void;
  previewTheme(theme: Theme): void;
  endPreview(): void;
  addCustom(theme: Theme): CustomSave;
  removeCustom(name: string): boolean;
};

function cacheVars(storage: ThemeStorage | null, applied: AppliedTheme): void {
  const theme = applied.kind === "named" ? applied.theme : null;
  const vars = theme ? { name: theme.name, scheme: theme.scheme, colors: theme.colors } : null;

  try {
    storage?.setItem(THEME_VARS_KEY, vars ? JSON.stringify(vars) : "");
  } catch (error) {
    console.warn("theme: could not cache the theme for boot", error);
  }
}

export function createThemeStore(host: ThemeHost): ThemeStore {
  const listeners = new Set<() => void>();
  let custom: readonly Theme[] | null = null;
  let state: ThemeState | null = null;

  const customThemes = (): readonly Theme[] => (custom ??= readCustomThemes(host.storage));
  const themes = (): readonly Theme[] => [...BUILT_IN_THEMES, ...namedThemes(), ...customThemes()];
  const current = (): ThemeState =>
    (state ??= { choice: readThemeChoice(host.storage), custom: customThemes(), unsaved: false });

  function set(next: ThemeState): void {
    state = next;
    listeners.forEach((listener) => listener());
  }

  function apply(choice: ThemeChoice): AppliedTheme | null {
    if (!host.root) {
      return null;
    }

    const applied = applyThemeChoice(host.root, choice, choice.kind === "named" ? themes() : []);

    if (applied.kind === "missing") {
      console.warn(`theme: "${applied.name}" is not installed; following the system`);
    }

    return applied;
  }

  function choose(choice: ThemeChoice): void {
    const applied = apply(choice);
    const saved = writeThemeChoice(host.storage, choice);

    if (applied) {
      cacheVars(host.storage, applied);
    }

    set({ ...current(), choice, unsaved: !saved });
  }

  return {
    state: current,
    subscribe(listener) {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    themes,
    applySaved: () => void apply(current().choice),
    choose,
    preview: (choice) => void apply(choice),
    previewTheme(theme) {
      if (host.root) {
        applyThemeChoice(host.root, { kind: "named", name: theme.name }, [theme]);
      }
    },
    endPreview: () => void apply(current().choice),
    addCustom(theme) {
      const result = saveCustomTheme(host.storage, customThemes(), theme);

      if (result.kind === "saved") {
        custom = result.themes;
        set({ ...current(), custom: result.themes });
      }

      return result;
    },
    removeCustom(name) {
      const left = removeCustomTheme(host.storage, customThemes(), name);

      if (left === null) {
        return false;
      }

      custom = left;
      set({ ...current(), custom: left });

      const chosen = current().choice;

      if (chosen.kind === "named" && chosen.name === name) {
        choose({ kind: "system" });
      }

      return true;
    },
  };
}

export const themeStore: ThemeStore = createThemeStore({
  storage: deviceStorage(),
  root: typeof document === "undefined" ? null : document.documentElement,
});
