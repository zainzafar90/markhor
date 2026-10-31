import type { ReactNode } from "react";

import type { MenuItem } from "./menu.tsx";

export type SelectChoice<T extends string> = {
  value: T;
  label: string;
  icon?: ReactNode;
  hint?: string;
  disabled?: boolean;
};

export function shownLabel<T extends string>(
  choices: readonly SelectChoice<T>[],
  value: T,
): string {
  return choices.find((choice) => choice.value === value)?.label ?? "";
}

export function choiceItems<T extends string>(
  choices: readonly SelectChoice<T>[],
  value: T,
  pick: (value: T) => void,
): MenuItem[] {
  return choices.map((choice) => ({
    id: choice.value === "" ? "__empty" : choice.value,
    label: choice.label,
    icon: choice.icon,
    hint: choice.hint,
    disabled: choice.disabled,
    checked: choice.value === value,
    run: () => pick(choice.value),
  }));
}
