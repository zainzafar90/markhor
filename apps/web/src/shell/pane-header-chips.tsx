import type { ReactElement } from "react";

import { ContextRing } from "../context/context-ring.tsx";
import { meterText } from "../context/context-meter-model.ts";
import { useChatContext } from "../context/use-chat-context.ts";
import { StatusRing } from "../status/status-ring.tsx";
import "../styles/desktop-header.css";

export function ContextChip(props: {
  conversationId: string;
  listed: boolean;
  onOpen(): void;
}): ReactElement | null {
  const { meter } = useChatContext(props.conversationId, props.listed);

  /* quiet until the window is nearly full; the session panel keeps the meter */
  if (meter.kind !== "filled" || meter.level === "ok") {
    return null;
  }

  const short = `${meter.percent}%`;
  const label = `Context ${meterText(meter)}`;

  return (
    <button
      type="button"
      className="header-chip"
      title={label}
      aria-label={`${label}. Open session panel`}
      onClick={props.onOpen}
    >
      <ContextRing meter={meter} />
      <span className="header-chip-mono" aria-hidden="true">
        {short}
      </span>
    </button>
  );
}

export function AgentsChip(props: { count: number; onOpen(): void }): ReactElement | null {
  if (props.count === 0) {
    return null;
  }

  const label = `${props.count} ${props.count === 1 ? "agent" : "agents"}`;

  return (
    <button
      type="button"
      className="header-chip"
      title={label}
      aria-label={`${label} running. Open session panel`}
      onClick={props.onOpen}
    >
      <StatusRing status="working" decorative />
      <span aria-hidden="true">{label}</span>
    </button>
  );
}
