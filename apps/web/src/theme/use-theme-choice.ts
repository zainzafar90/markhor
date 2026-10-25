import { useSyncExternalStore } from "react";

import { themeStore, type ThemeState } from "./theme-store.ts";

/* before first render; saved themes never flash */
export function applySavedTheme(): void {
  themeStore.applySaved();
}

export function useThemeState(): ThemeState {
  return useSyncExternalStore(themeStore.subscribe, themeStore.state);
}
