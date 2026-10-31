import type { ReactElement, ReactNode } from "react";

import { useSyncSnapshot } from "../app/app-context.tsx";
import { CloseIcon } from "../art/icon.tsx";
import type { Harness } from "../contract/harness-contract.ts";
import { effortChoices, effortOptions } from "../controls/effort-choices.ts";
import { effortLabel } from "../controls/agent-controls.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { HarnessMark } from "../harness/harness-mark.tsx";
import { modelChoices } from "../models/model-choices.ts";
import { SelectField } from "../ui/select-field.tsx";
import { useModelList } from "../models/use-model-list.ts";
import { shownEffort, shownModel, type FanOutTarget } from "./fan-out-target.ts";

type RowProps = {
  label: string;
  target: FanOutTarget;
  /* null: the agent is fixed, as for the open chat */
  onHarness: ((harness: Harness) => void) | null;
  onModel(model: string): void;
  onEffort(effort: string): void;
  onRemove: (() => void) | null;
};

function Select(props: {
  label: string;
  value: string;
  options: readonly { id: string; label: string; icon?: ReactNode }[];
  onChange(value: string): void;
}): ReactElement {
  return (
    <div className="fan-out-select">
      <SelectField
        compact
        label={props.label}
        value={props.value}
        choices={props.options.map((option) => ({ ...option, value: option.id }))}
        onChange={props.onChange}
      />
    </div>
  );
}

export function FanOutTargetRow(props: RowProps): ReactElement {
  const { target } = props;
  const { environment } = useSyncSnapshot();
  const { list } = useModelList(target.harness, true);
  const model = shownModel(target);
  const models = modelChoices(list, model).map((choice) => ({
    id: choice.id,
    label: choice.label,
  }));
  const efforts = effortOptions(effortChoices(list, target.harness, model), shownEffort(target));
  const harnesses = environment?.harnesses ?? [target.harness];

  return (
    <li className="fan-out-row">
      {props.onHarness === null ? (
        <span className="fan-out-row-name">
          <HarnessMark harness={target.harness} label="" size={13} />
          {HARNESS_LABEL[target.harness]}
          <span className="fan-out-row-note">this chat</span>
        </span>
      ) : (
        <Select
          label={`${props.label} agent`}
          value={target.harness}
          options={harnesses.map((harness) => ({
            id: harness,
            label: HARNESS_LABEL[harness],
            icon: <HarnessMark harness={harness} label="" size={13} />,
          }))}
          onChange={(value) => {
            const picked = harnesses.find((harness) => harness === value);

            if (picked !== undefined) {
              props.onHarness?.(picked);
            }
          }}
        />
      )}
      <Select
        label={`${props.label} model`}
        value={model}
        options={models}
        onChange={props.onModel}
      />
      <Select
        label={`${props.label} effort`}
        value={shownEffort(target)}
        options={efforts.map((effort) => ({ id: effort, label: effortLabel(effort) }))}
        onChange={props.onEffort}
      />
      {props.onRemove !== null && (
        <button
          type="button"
          className="fan-out-remove"
          aria-label={`Remove ${props.label}`}
          onClick={props.onRemove}
        >
          <CloseIcon size={12} />
        </button>
      )}
    </li>
  );
}
