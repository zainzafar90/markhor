import { DEFAULT_THEME_NAME, type ThemeChoice } from "../theme/theme-choice.ts";
import type { Theme } from "../theme/theme-roles.ts";

export type LookOption = { key: string; choice: ThemeChoice; label: string };

export function choiceKey(choice: ThemeChoice): string {
  return choice.kind === "named" ? `named:${choice.name}` : choice.kind;
}

/* setup offers three looks; Settings has the rest */
export function lookOptions(featured: readonly Theme[]): LookOption[] {
  const base = featured.find((theme) => theme.name === DEFAULT_THEME_NAME);
  const named: ThemeChoice = { kind: "named", name: DEFAULT_THEME_NAME };
  const markhor: LookOption[] =
    base === undefined ? [] : [{ key: choiceKey(named), choice: named, label: base.label }];

  return [
    ...markhor,
    { key: "system", choice: { kind: "system" }, label: "System" },
    { key: "light", choice: { kind: "light" }, label: "Paper" },
  ];
}
