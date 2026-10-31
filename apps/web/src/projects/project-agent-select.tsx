import { useId, useSyncExternalStore, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import { HARNESSES, type Harness } from "../contract/agent/harness-contract.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { harnessSelectChoice } from "../harness/harness-select-choice.tsx";
import type { SelectChoice } from "../ui/select-choices.ts";
import { SelectField } from "../ui/select-field.tsx";

function asHarness(value: string): Harness | null {
  return HARNESSES.find((harness) => harness === value) ?? null;
}

/* null means the server's default agent */
export function ProjectAgentSelect(props: {
  session: AppSession;
  value: Harness | null;
  allowDefault: boolean;
  onChange(harness: Harness | null): void;
}): ReactElement {
  const id = useId();
  const { environment } = useSyncExternalStore(
    props.session.sync.subscribe,
    props.session.sync.snapshot,
  );
  const enabled = environment?.harnesses ?? [];
  const first = enabled[0];
  const choices: SelectChoice<string>[] = [
    ...(props.allowDefault
      ? [
          {
            value: "",
            label: first ? `Server default (${HARNESS_LABEL[first]})` : "Server default",
          },
        ]
      : []),
    ...enabled.map(harnessSelectChoice),
  ];

  return (
    <div className="form-field">
      <label htmlFor={id}>Default agent</label>
      <SelectField
        id={id}
        label="Default agent"
        value={props.value ?? ""}
        choices={choices}
        onChange={(value) => props.onChange(asHarness(value))}
      />
    </div>
  );
}
