import type { ReactElement, ReactNode } from "react";

import { Tooltip } from "./tooltip.tsx";

/* children: one 16px svg from ui/icons.tsx */
export function IconButton(props: {
  label: string;
  onClick(): void;
  disabled?: boolean;
  tone?: "plain" | "danger";
  children: ReactNode;
}): ReactElement {
  return (
    <Tooltip label={props.label}>
      <button
        type="button"
        className="tool-button"
        data-tone={props.tone ?? "plain"}
        aria-label={props.label}
        disabled={props.disabled}
        onClick={props.onClick}
      >
        {props.children}
      </button>
    </Tooltip>
  );
}
