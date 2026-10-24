import { useId, type ReactElement } from "react";

import { HARNESSES, type Harness } from "../contract/harness-contract.ts";
import { HARNESS_LABEL, type HarnessPicker as Picker } from "./harness-choice.ts";

function asHarness(value: string): Harness | undefined {
  return HARNESSES.find((harness) => harness === value);
}

/* shown only when the server enables several */
export function HarnessPicker(props: {
  picker: Picker;
  onChoose(harness: Harness): void;
}): ReactElement | null {
  const id = useId();
  const { picker } = props;

  if (picker.kind !== "choose") {
    return null;
  }

  return (
    <div className="harness-picker">
      <label htmlFor={id}>Agent for new chats</label>
      <select
        id={id}
        value={picker.selected}
        onChange={(event) => {
          const harness = asHarness(event.target.value);

          if (harness) {
            props.onChoose(harness);
          }
        }}
      >
        {picker.options.map((harness) => (
          <option key={harness} value={harness}>
            {HARNESS_LABEL[harness]}
          </option>
        ))}
      </select>
    </div>
  );
}
