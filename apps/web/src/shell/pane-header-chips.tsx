import type { ReactElement } from "react";

import { BranchIcon } from "../art/icon.tsx";
import { ContextRing } from "../context/context-ring.tsx";
import { formatTokens, meterText } from "../context/context-meter-model.ts";
import { useChatContext } from "../context/use-chat-context.ts";
import type { GitStatusReply } from "../contract/git-status-contract.ts";
import { StatusRing } from "../status/status-ring.tsx";
import "../styles/desktop-header.css";

export function ContextChip(props: {
  conversationId: string;
  listed: boolean;
  onOpen(): void;
}): ReactElement | null {
  const { meter } = useChatContext(props.conversationId, props.listed);

  if (meter.kind === "unknown") {
    return null;
  }

  const short =
    meter.kind === "filled"
      ? `${meter.percent}% · ${formatTokens(meter.used)}`
      : formatTokens(meter.used);
  const label = `Context ${meterText(meter)}`;

  return (
    <button
      type="button"
      className="header-chip tabular"
      title={label}
      aria-label={`${label}. Open session panel`}
      onClick={props.onOpen}
    >
      <ContextRing meter={meter} />
      <span aria-hidden="true">{short}</span>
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
      aria-label={`${label} running. Open session panel`}
      onClick={props.onOpen}
    >
      <StatusRing status="working" decorative />
      <span aria-hidden="true">{label}</span>
    </button>
  );
}

export function BranchChip(props: {
  status: GitStatusReply | null;
  onOpen(): void;
}): ReactElement | null {
  const { status } = props;

  if (status === null || status.branch === null) {
    return null;
  }

  const ahead = status.ahead ?? 0;
  const aheadNote = ahead > 0 ? `, ${ahead} ahead` : "";

  return (
    <button
      type="button"
      className="header-chip header-chip-branch"
      title={`${status.branch}${aheadNote}`}
      aria-label={`Branch ${status.branch}${aheadNote}. Open session panel`}
      onClick={props.onOpen}
    >
      <BranchIcon size={13} />
      <span className="header-chip-name" aria-hidden="true">
        {status.branch}
      </span>
      {ahead > 0 && (
        <span className="tabular" aria-hidden="true">
          ↑{ahead}
        </span>
      )}
    </button>
  );
}
