import { useId, type ReactElement } from "react";

import { MachineIcon } from "../art/icon.tsx";
import type { TargetAccount } from "../contract/transfer/transfer-preview-contract.ts";
import { SelectField } from "../ui/select-field.tsx";
import type { MoveEnv } from "./transfer-machines.ts";

/* "" is the Default account */
const DEFAULT_ACCOUNT = "";

export function TransferAccountSelect(props: {
  accounts: readonly TargetAccount[];
  value: string | null;
  onChange(accountId: string | null): void;
}): ReactElement | null {
  const id = useId();

  if (props.accounts.length === 0) {
    return null;
  }

  return (
    <div className="form-field form-inline">
      <label htmlFor={id}>Account</label>
      <SelectField
        id={id}
        label="Account"
        value={props.value ?? DEFAULT_ACCOUNT}
        choices={[
          { value: DEFAULT_ACCOUNT, label: "Default" },
          ...props.accounts.map((account) => ({ value: account.account_id, label: account.label })),
        ]}
        onChange={(next) => props.onChange(next === DEFAULT_ACCOUNT ? null : next)}
      />
    </div>
  );
}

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
