import type { ReactElement } from "react";

import {
  PR_LIST_STATES,
  type PrListFilter,
  type PrListState,
} from "../../../contract/git/pull-request-list-contract.ts";
import { SelectField } from "../../../ui/select-field.tsx";

const STATE_LABELS: Record<PrListState, string> = {
  open: "Open",
  closed: "Closed",
  merged: "Merged",
};

const ANY_LABEL = "";

type Flag = "mine" | "review_requested" | "draft";

const FLAGS: readonly { flag: Flag; label: string }[] = [
  { flag: "mine", label: "Mine" },
  { flag: "review_requested", label: "Review requested" },
  { flag: "draft", label: "Draft" },
];

export function PrFilterBar(props: {
  filter: PrListFilter;
  labels: readonly string[];
  grouped: boolean;
  onChange(filter: PrListFilter): void;
  onGroupedChange(grouped: boolean): void;
}): ReactElement {
  const { filter } = props;
  const choices = [
    { value: ANY_LABEL, label: "Any label" },
    ...props.labels.map((name) => ({ value: name, label: name })),
  ];

  return (
    <div className="pr-filter" role="group" aria-label="Pull request filters">
      {PR_LIST_STATES.map((state) => (
        <button
          key={state}
          type="button"
          className="button small quiet pr-filter-toggle"
          aria-pressed={filter.state === state}
          onClick={() => props.onChange({ ...filter, state })}
        >
          {STATE_LABELS[state]}
        </button>
      ))}
      {FLAGS.map(({ flag, label }) => (
        <button
          key={flag}
          type="button"
          className="button small quiet pr-filter-toggle"
          aria-pressed={filter[flag]}
          onClick={() => props.onChange({ ...filter, [flag]: !filter[flag] })}
        >
          {label}
        </button>
      ))}
      <button
        type="button"
        className="button small quiet pr-filter-toggle"
        aria-pressed={props.grouped}
        onClick={() => props.onGroupedChange(!props.grouped)}
      >
        Group by review
      </button>
      <SelectField
        label="Label"
        compact
        choices={choices}
        value={filter.label ?? ANY_LABEL}
        onChange={(value) =>
          props.onChange({ ...filter, label: value === ANY_LABEL ? null : value })
        }
      />
    </div>
  );
}
