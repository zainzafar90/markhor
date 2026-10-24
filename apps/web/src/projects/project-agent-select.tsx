import { useId, useSyncExternalStore, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import { HARNESSES, type Harness } from "../contract/harness-contract.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";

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

  return (
    <div className="form-field">
      <label htmlFor={id}>Default agent</label>
      <select
        id={id}
        value={props.value ?? ""}
        onChange={(event) => props.onChange(asHarness(event.target.value))}
      >
        {props.allowDefault && (
          <option value="">
            {first ? `Server default (${HARNESS_LABEL[first]})` : "Server default"}
          </option>
        )}
        {enabled.map((harness) => (
          <option key={harness} value={harness}>
            {HARNESS_LABEL[harness]}
          </option>
        ))}
      </select>
    </div>
  );
}
