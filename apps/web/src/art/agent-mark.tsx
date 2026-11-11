import type { ReactElement } from "react";

import "../styles/motion/agent-mark.css";
import { MarkhorMark } from "./markhor-mark.tsx";

export type AgentMarkState = "working" | "done" | "failed";

export function AgentMark(props: {
  state: AgentMarkState;
  onDone?: () => void;
  trailing?: boolean;
}): ReactElement {
  return (
    <span
      className="agent-mark"
      data-state={props.state}
      data-trail={props.trailing || undefined}
      aria-hidden="true"
      onAnimationEnd={(event) => {
        event.currentTarget.hidden = true;
        props.onDone?.();
      }}
    >
      <MarkhorMark size="100%" />
    </span>
  );
}
