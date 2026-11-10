import { useSyncExternalStore } from "react";

import { watchSchemeForContrast } from "../feel/feel-contrast-apply.ts";
import { themeStore, type ThemeState } from "./theme-store.ts";

/* before first render; saved themes never flash */
export function applySavedTheme(): void {
  themeStore.applySaved();
  watchSchemeForContrast(themeStore.endPreview);
}

export function useThemeState(): ThemeState {
  return useSyncExternalStore(themeStore.subscribe, themeStore.state);
}
