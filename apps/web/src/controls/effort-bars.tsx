import type { ReactElement } from "react";

export function EffortBars(): ReactElement {
  return (
    <svg
      className="chip-icon"
      viewBox="0 0 16 16"
      width="12"
      height="12"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.6"
      strokeLinecap="round"
      aria-hidden="true"
    >
      <path d="M3 13v-3M6.3 13V8M9.6 13V5.5M13 13V3" />
    </svg>
  );
}
