import type { ReactElement } from "react";

import "../styles/motion/agent-mark.css";
import { MarkhorMark } from "./markhor-mark.tsx";

export type AgentMarkState = "working" | "done" | "failed";

export function AgentMark(props: { state: AgentMarkState }): ReactElement {
  return (
    <span className="agent-mark" data-state={props.state} aria-hidden="true">
      <MarkhorMark size="100%" />
    </span>
  );
}
