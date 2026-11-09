import type { ReactElement, ReactNode } from "react";

import { useSyncSnapshot } from "../app/app-context.tsx";
import { CloseIcon } from "../art/icon.tsx";
import { effortChoices, effortOptions } from "../controls/effort-choices.ts";
import { effortLabel } from "../controls/agent-controls.ts";
import { agentKeys, optionLabel } from "../harness/harness-choice.ts";
import { HarnessMark } from "../harness/harness-mark.tsx";
import { modelChoices } from "../models/model-choices.ts";
import { SelectField } from "../ui/select-field.tsx";
import { useModelList } from "../models/use-model-list.ts";
import {
  shownEffort,
  shownModel,
  targetFromKey,
  targetKey,
  type ChatGroupTarget,
} from "./chat-group-target.ts";

type RowProps = {
  label: string;
  target: ChatGroupTarget;
  /* null: agent is fixed, as for open chat */
  onAgent: ((target: ChatGroupTarget) => void) | null;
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
    <div className="chat-group-select">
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

export function ChatGroupTargetRow(props: RowProps): ReactElement {
  const { target } = props;
  const { environment } = useSyncSnapshot();
  const { list } = useModelList(target.harness, true, target.acpAgent ?? null);
  const model = shownModel(target);
  const models = modelChoices(list, model).map((choice) => ({
    id: choice.id,
    label: choice.label,
  }));
  const efforts = effortOptions(effortChoices(list, target.harness, model), shownEffort(target));
  const acpAgents = environment?.acp_agents ?? [];
  const keys = agentKeys(environment?.harnesses ?? [target.harness], acpAgents);

  return (
    <li className="chat-group-row">
      {props.onAgent === null ? (
        <span className="chat-group-row-name">
          <HarnessMark harness={target.harness} acpAgent={target.acpAgent} label="" size={13} />
          {optionLabel(targetKey(target), acpAgents)}
          <span className="chat-group-row-note">this chat</span>
        </span>
      ) : (
        <Select
          label={`${props.label} agent`}
          value={targetKey(target)}
          options={keys.map((key) => ({
            id: key,
            label: optionLabel(key, acpAgents),
            icon: (
              <HarnessMark
                harness={targetFromKey(key)?.harness ?? null}
                acpAgent={targetFromKey(key)?.acpAgent}
                label=""
                size={13}
              />
            ),
          }))}
          onChange={(value) => {
            const picked = targetFromKey(value);

            if (picked !== null) {
              props.onAgent?.(picked);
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
          className="chat-group-remove"
          aria-label={`Remove ${props.label}`}
          onClick={props.onRemove}
        >
          <CloseIcon size={12} />
        </button>
      )}
    </li>
  );
}
