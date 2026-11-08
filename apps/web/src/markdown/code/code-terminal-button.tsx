import type { ReactElement } from "react";

import { TerminalIcon } from "./code-icons.tsx";

/* pasted without Enter: the person runs it */
export function CodeTerminalButton(props: {
  code: string;
  open(code: string): void;
}): ReactElement {
  return (
    <button
      type="button"
      className="md-code-action"
      aria-label="Paste into the terminal"
      onClick={() => props.open(props.code)}
    >
      <TerminalIcon />
      <span aria-hidden="true">Terminal</span>
    </button>
  );
}
