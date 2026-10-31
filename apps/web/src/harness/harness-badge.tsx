import type { ReactElement } from "react";

import type { Harness } from "../contract/agent/harness-contract.ts";
import { HARNESS_LABEL } from "./harness-choice.ts";

export function HarnessBadge(props: { harness: Harness | null }): ReactElement | null {
  if (props.harness === null) {
    return null;
  }

  return <span className="harness-badge">{HARNESS_LABEL[props.harness]}</span>;
}
