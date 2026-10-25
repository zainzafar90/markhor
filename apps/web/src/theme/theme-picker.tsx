import { lazy, Suspense, useState, type ReactElement } from "react";

import { Segmented, type SegmentOption } from "../ui/segmented.tsx";
import { parseThemeChoice, serializeThemeChoice } from "./theme-choice.ts";
import { ThemeList } from "./theme-list.tsx";
import { themeStore } from "./theme-store.ts";
import { useThemeState } from "./use-theme-choice.ts";

const ThemeImportDialog = lazy(() =>
  import("./theme-import-dialog.tsx").then((module) => ({ default: module.ThemeImportDialog })),
);

const BASE_OPTIONS: readonly SegmentOption<string>[] = [
  { value: "system", label: "System" },
  { value: "light", label: "Light" },
  { value: "dark", label: "Dark" },
];

export function ThemePicker(): ReactElement {
  const state = useThemeState();
  const [importing, setImporting] = useState(false);
  const value = serializeThemeChoice(state.choice);
  const options =
    state.choice.kind === "named" ? [...BASE_OPTIONS, { value, label: "Named" }] : BASE_OPTIONS;

  return (
    <div className="theme-picker">
      <span className="label">Theme</span>
      <Segmented
        label="Theme"
        options={options}
        value={value}
        stretch
        onChange={(next) => themeStore.choose(parseThemeChoice(next))}
      />
      {state.unsaved && (
        <p className="form-hint">This device would not save the theme; it lasts until reload.</p>
      )}
      <ThemeList state={state} />
      <button type="button" className="button small" onClick={() => setImporting(true)}>
        Import VS Code theme…
      </button>
      {importing && (
        <Suspense fallback={null}>
          <ThemeImportDialog onClose={() => setImporting(false)} />
        </Suspense>
      )}
    </div>
  );
}
