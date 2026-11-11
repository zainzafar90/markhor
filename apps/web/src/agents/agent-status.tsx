import type { ReactElement } from "react";

import type { AgentCliView } from "../contract/agent/agent-cli-contract.ts";
import { statusFacts, type Tone } from "./agent-card-model.ts";
import { CheckIcon } from "../ui/icons.tsx";

/* signed out reads as plain muted text */
export function rowStatus(view: AgentCliView): { label: string; tone: Tone } | null {
  if (view.status === "not_installed") {
    return null;
  }

  const facts = statusFacts(view);

  return view.status === "signed_out" ? { ...facts, tone: "muted" } : facts;
}

function WarnIcon(): ReactElement {
  return (
    <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" strokeWidth="1.5" aria-hidden="true">
      <path d="M8 2.5 14 13H2zM8 6.5v3M8 11.3h.01" strokeLinecap="round" strokeLinejoin="round" />
    </svg>
  );
}

export function StatusWord(props: { label: string; tone: Tone }): ReactElement {
  return (
    <span className={`agent-status agent-status-${props.tone}`}>
      {props.tone === "ok" && <CheckIcon />}
      {props.tone === "warn" && <WarnIcon />}
      {props.label}
    </span>
  );
}
