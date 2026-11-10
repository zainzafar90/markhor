import { applyContrast } from "../feel/feel-contrast-apply.ts";
import { BUILT_IN_THEMES } from "./theme-builtins.ts";
import {
  applyThemeChoice,
  DEFAULT_THEME_NAME,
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
import { PUBLISHED_THEME_NAME } from "./published/published-theme-contract.ts";
import { loadMoreThemes, namedThemes } from "./theme-named.ts";
import type { Theme } from "./theme-roles.ts";

export type ThemeState = {
  readonly choice: ThemeChoice;
  readonly custom: readonly Theme[];
  /* server-shared; null until read */
  readonly published: Theme | null;
  /* storage refused; the choice lasts this page only */
  readonly unsaved: boolean;
};

type ThemeHost = { storage: ThemeStorage | null; root: ThemeTarget | null };

/* the app-lifetime owner; storage only persists it */
type ThemeStore = {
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
  setPublished(theme: Theme | null): void;
};

export function createThemeStore(host: ThemeHost): ThemeStore {
  const listeners = new Set<() => void>();
  let custom: readonly Theme[] | null = null;
  let state: ThemeState | null = null;
  let published: Theme | null = null;

  const customThemes = (): readonly Theme[] => (custom ??= readCustomThemes(host.storage));
  const themes = (): readonly Theme[] => [
    ...BUILT_IN_THEMES,
    ...namedThemes(),
    ...customThemes(),
    ...(published ? [published] : []),
  ];
  const current = (): ThemeState =>
    (state ??= {
      choice: readThemeChoice(host.storage),
      custom: customThemes(),
      published,
      unsaved: false,
    });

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
      console.error(`theme: "${applied.name}" is not installed; using the default theme`);

      if (choice.kind === "named" && choice.name !== DEFAULT_THEME_NAME) {
        state = { ...current(), choice: { kind: "named", name: DEFAULT_THEME_NAME } };
        return apply(state.choice);
      }
    }

    applyContrast(host.root, applied);

    return applied;
  }

  function choose(choice: ThemeChoice): void {
    const applied = apply(choice);
    const theme = applied?.kind === "named" ? applied.theme : null;
    const saved = writeThemeChoice(host.storage, choice, theme);

    set({ ...current(), choice, unsaved: !saved });
  }

  function applySaved(): void {
    const { choice } = current();

    /* boot colours stand until the server answers */
    if (choice.kind === "named" && choice.name === PUBLISHED_THEME_NAME && !published) {
      return;
    }

    if (choice.kind !== "named" || themes().some((theme) => theme.name === choice.name)) {
      apply(choice);
      return;
    }

    /* saved theme may be in the extra chunk */
    loadMoreThemes()
      .catch((error: unknown) => console.warn("theme: extra palettes failed to load", error))
      .then(() => apply(current().choice));
  }

  return {
    state: current,
    subscribe(listener) {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    themes,
    applySaved,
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
    setPublished(theme) {
      published = theme;
      set({ ...current(), published: theme });

      const chosen = current().choice;

      if (chosen.kind === "named" && chosen.name === PUBLISHED_THEME_NAME) {
        if (theme) {
          apply(chosen);
        } else {
          choose({ kind: "system" });
        }
      }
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
