import type { ReactElement } from "react";

import { Segmented, type SegmentOption } from "../ui/segmented.tsx";
import { parseThemeChoice, serializeThemeChoice } from "./theme-choice.ts";
import { useThemeChoice } from "./use-theme-choice.ts";

const BASE_OPTIONS: readonly SegmentOption<string>[] = [
  { value: "system", label: "System" },
  { value: "light", label: "Light" },
  { value: "dark", label: "Dark" },
];

export function ThemePicker(): ReactElement {
  const [choice, choose] = useThemeChoice();
  const value = serializeThemeChoice(choice);
  const options =
    choice.kind === "named" ? [...BASE_OPTIONS, { value, label: choice.name }] : BASE_OPTIONS;

  return (
    <div className="theme-picker">
      <span className="label">Theme</span>
      <Segmented
        label="Theme"
        options={options}
        value={value}
        stretch
        onChange={(next) => choose(parseThemeChoice(next))}
      />
    </div>
  );
}
