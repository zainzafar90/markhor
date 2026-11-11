import type { ReactElement, ReactNode } from "react";

import { AgentLogo } from "./agent-logo.tsx";
import { StatusWord } from "./agent-status.tsx";
import type { Tone } from "./agent-card-model.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";

const NO_STATUS: { label: string; tone: Tone } = { label: "Not reported", tone: "muted" };

/* one panel row; below holds details and panels */
export function AgentRowShell(props: {
  harness: Harness;
  acpAgent?: string;
  name: string;
  version?: string | null;
  line: ReactNode;
  status: { label: string; tone: Tone } | null;
  actions: ReactNode;
  below?: ReactNode;
}): ReactElement {
  return (
    <li className="agent-row" aria-label={props.name}>
      <div className="agent-row-main">
        <AgentLogo harness={props.harness} acpAgent={props.acpAgent} name={props.name} />
        <div className="agent-row-text">
          <h3 className="agent-name">
            {props.name}
            {props.version != null && <span className="agent-version">{props.version}</span>}
          </h3>
          {props.line !== null && <p className="agent-line">{props.line}</p>}
        </div>
        <StatusWord {...(props.status ?? NO_STATUS)} />
        <div className="agent-actions">{props.actions}</div>
      </div>
      {props.below}
    </li>
  );
}
