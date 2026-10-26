import { useId, type ReactElement } from "react";

import type { AcpAgent } from "../contract/acp-agent-contract.ts";
import { optionLabel, type HarnessPicker as Picker } from "./harness-choice.ts";

/* shown only when the server enables several */
export function HarnessPicker(props: {
  picker: Picker;
  acpAgents: readonly AcpAgent[];
  onChoose(key: string): void;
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
          const key = picker.options.find((option) => option === event.target.value);

          if (key !== undefined) {
            props.onChoose(key);
          }
        }}
      >
        {picker.options.map((key) => (
          <option key={key} value={key}>
            {optionLabel(key, props.acpAgents)}
          </option>
        ))}
      </select>
    </div>
  );
}
