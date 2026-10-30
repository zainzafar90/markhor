import type { ReactElement } from "react";

import { ControlMenu } from "../../controls/control-menu.tsx";

export type SelectChoice<T extends string> = { value: T; label: string };

/* the composer's menu button in a settings row */
export function SettingsSelect<T extends string>(props: {
  label: string;
  choices: readonly SelectChoice<T>[];
  value: T;
  onChange(value: T): void;
  onWanted?(): void;
}): ReactElement {
  const shown = props.choices.find((choice) => choice.value === props.value)?.label ?? "";

  return (
    <div className="settings-select">
      <ControlMenu
        label={props.label}
        shown={shown}
        busy={false}
        onWanted={props.onWanted}
        items={props.choices.map((choice) => ({
          id: choice.value,
          label: choice.label,
          checked: choice.value === props.value,
          run: () => props.onChange(choice.value),
        }))}
      />
    </div>
  );
}
