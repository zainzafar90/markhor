import { useId, type ReactElement } from "react";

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
      <select id={id} value={props.value} onChange={(event) => props.onChange(event.target.value)}>
        {props.targets.map((target) => (
          <option key={target.key} value={target.key}>
            {target.label}
          </option>
        ))}
      </select>
    </div>
  );
}
