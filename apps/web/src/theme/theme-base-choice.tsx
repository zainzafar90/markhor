import type { ReactElement } from "react";

import { Segmented, type SegmentOption } from "../ui/segmented.tsx";
import { parseThemeChoice, serializeThemeChoice } from "./theme-choice.ts";
import { revealTheme } from "./theme-reveal.ts";
import { themeStore, type ThemeState } from "./theme-store.ts";
import { useNamedThemes } from "./use-named-themes.ts";

const BASE_OPTIONS: readonly SegmentOption<string>[] = [
  { value: "system", label: "System" },
  { value: "light", label: "Light" },
  { value: "dark", label: "Dark" },
];

/* a named theme reads as its own light or dark */
export function ThemeBaseChoice(props: { state: ThemeState }): ReactElement {
  const named = useNamedThemes();
  const { choice, custom, published } = props.state;
  const chosen =
    choice.kind === "named"
      ? [...named, ...custom, ...(published ? [published] : [])].find(
          (theme) => theme.name === choice.name,
        )
      : null;

  return (
    <Segmented
      stretch
      label="Appearance"
      options={BASE_OPTIONS}
      value={chosen?.scheme ?? serializeThemeChoice(choice)}
      onChange={(next) => revealTheme(() => themeStore.choose(parseThemeChoice(next)))}
    />
  );
}
