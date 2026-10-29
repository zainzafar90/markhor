import type { ReactElement } from "react";

import type { Harness } from "../contract/harness-contract.ts";
import { HARNESS_LABEL } from "./harness-choice.ts";
import { MARK_PATHS } from "./harness-mark-paths.ts";

export function HarnessMark(props: {
  harness: Harness | null;
  size?: number;
}): ReactElement | null {
  if (props.harness === null) {
    return null;
  }

  const size = props.size ?? 13;
  const label = HARNESS_LABEL[props.harness];

  if (props.harness === "pi") {
    return (
      <span className="harness-mark-pi" role="img" aria-label={label} style={{ fontSize: size }}>
        π
      </span>
    );
  }

  const path = MARK_PATHS[props.harness];

  return (
    <svg
      className="harness-mark"
      width={size}
      height={size}
      viewBox="0 0 16 16"
      fill="none"
      stroke={path.stroke}
      strokeWidth={1.7}
      strokeLinecap="round"
      strokeLinejoin="round"
      role="img"
      aria-label={label}
    >
      <title>{label}</title>
      <path d={path.d} />
    </svg>
  );
}
