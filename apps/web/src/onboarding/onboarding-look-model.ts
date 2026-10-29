import { DARK_THEME, LIGHT_THEME } from "../theme/theme-builtins.ts";
import type { ThemeChoice } from "../theme/theme-choice.ts";
import type { Roundness } from "../theme/roundness-store.ts";
import type { Theme } from "../theme/theme-roles.ts";

/* what a monitor shows: one theme, or the system split down the middle */
export type LookShows =
  | { kind: "one"; theme: Theme }
  | { kind: "split"; left: Theme; right: Theme };

export type ThemeOption = {
  key: string;
  choice: ThemeChoice;
  label: string;
  sub: string;
  shows: LookShows;
};

export type RoundnessOption = { value: Roundness; label: string; sub: string };

export const ROUNDNESS_OPTIONS: readonly RoundnessOption[] = [
  { value: "sharp", label: "Sharp", sub: "4 px" },
  { value: "soft", label: "Soft", sub: "10 px" },
  { value: "round", label: "Round", sub: "pills" },
];

export function choiceKey(choice: ThemeChoice): string {
  return choice.kind === "named" ? `named:${choice.name}` : choice.kind;
}

/* system, the two built-ins, then each featured theme */
export function themeOptions(featured: readonly Theme[]): ThemeOption[] {
  const named = featured.map<ThemeOption>((theme) => {
    const choice: ThemeChoice = { kind: "named", name: theme.name };

    return {
      key: choiceKey(choice),
      choice,
      label: theme.label,
      sub: theme.scheme,
      shows: { kind: "one", theme },
    };
  });

  return [
    {
      key: "system",
      choice: { kind: "system" },
      label: "System",
      sub: "follows your system",
      shows: { kind: "split", left: DARK_THEME, right: LIGHT_THEME },
    },
    {
      key: "light",
      choice: { kind: "light" },
      label: "Paper",
      sub: "light",
      shows: { kind: "one", theme: LIGHT_THEME },
    },
    {
      key: "dark",
      choice: { kind: "dark" },
      label: "Night",
      sub: "dark",
      shows: { kind: "one", theme: DARK_THEME },
    },
    ...named,
  ];
}

/* -1 when the saved choice is a theme this list does not offer */
export function chosenIndex(options: readonly { key: string }[], key: string): number {
  return options.findIndex((option) => option.key === key);
}
