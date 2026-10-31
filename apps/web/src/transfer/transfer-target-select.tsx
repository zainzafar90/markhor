import { useId, type ReactElement } from "react";

import { MachineIcon } from "../art/icon.tsx";
import { SelectField } from "../ui/select-field.tsx";
import type { MoveEnv } from "./transfer-machines.ts";

/* one target reads as text; several make a choice */
export function TransferTargetSelect(props: {
  targets: readonly MoveEnv[];
  value: string;
  locked: boolean;
  onChange(key: string): void;
}): ReactElement {
  const id = useId();
  const current = props.targets.find((target) => target.key === props.value);

  if (props.locked || props.targets.length === 1) {
    return (
      <p className="transfer-target">
        Move to <strong>{current?.label}</strong>
      </p>
    );
  }

  return (
    <div className="form-field form-inline">
      <label htmlFor={id}>Move to</label>
      <SelectField
        id={id}
        label="Move to"
        value={props.value}
        choices={props.targets.map((target) => ({
          value: target.key,
          label: target.label,
          icon: <MachineIcon size={15} />,
        }))}
        onChange={props.onChange}
      />
    </div>
  );
}
