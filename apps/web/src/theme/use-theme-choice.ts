import { useCallback, useState } from "react";

import {
  applyThemeChoice,
  deviceStorage,
  readThemeChoice,
  writeThemeChoice,
  type ThemeChoice,
} from "./theme-choice.ts";

/* before first render, so a saved theme never flashes */
export function applySavedTheme(): void {
  applyAndReport(readThemeChoice(deviceStorage()));
}

function applyAndReport(choice: ThemeChoice): void {
  const applied = applyThemeChoice(document.documentElement, choice);

  if (applied.kind === "missing") {
    console.warn(`theme: "${applied.name}" is not installed; following the system`);
  }
}

export function useThemeChoice(): [ThemeChoice, (choice: ThemeChoice) => void] {
  const [choice, setChoice] = useState(() => readThemeChoice(deviceStorage()));

  const choose = useCallback((next: ThemeChoice) => {
    setChoice(next);
    applyAndReport(next);
    writeThemeChoice(deviceStorage(), next);
  }, []);

  return [choice, choose];
}
