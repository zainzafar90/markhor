import type { Harness } from "../contract/agent/harness-contract.ts";
import type { SelectChoice } from "../ui/select-choices.ts";
import { HARNESS_LABEL } from "./harness-choice.ts";
import { HarnessMark } from "./harness-mark.tsx";

export function harnessSelectChoice(harness: Harness): SelectChoice<string> {
  return {
    value: harness,
    label: HARNESS_LABEL[harness],
    icon: <HarnessMark harness={harness} label="" size={15} />,
  };
}
