import type { ReactElement } from "react";

import type { AgentCliView } from "../contract/agent/agent-cli-contract.ts";
import { statusFacts, type Tone } from "./agent-card-model.ts";

/* signed out reads as plain muted text */
export function rowStatus(view: AgentCliView): { label: string; tone: Tone } | null {
  if (view.status === "not_installed") {
    return null;
  }

  const facts = statusFacts(view);

  return view.status === "signed_out" ? { ...facts, tone: "muted" } : facts;
}

export function StatusWord(props: { label: string; tone: Tone }): ReactElement {
  return <span className={`agent-status agent-status-${props.tone}`}>{props.label}</span>;
}
