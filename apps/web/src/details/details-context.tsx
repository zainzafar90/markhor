import { useState, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { compactChat } from "../context/compact-chat.ts";
import { ContextBar } from "../context/context-bar.tsx";
import { formatTokens } from "../context/context-meter-model.ts";
import { useChatContext } from "../context/use-chat-context.ts";
import { DetailsSection } from "./details-section.tsx";

type CompactState =
  | { kind: "idle" }
  | { kind: "queued"; runsBefore: number | null }
  | { kind: "failed"; message: string };

/* ponytail: one bar; the agent reports no system/files/chat split */
export function DetailsContext(props: { conversationId: string; listed: boolean }): ReactElement {
  const session = useAppSession();
  const context = useChatContext(props.conversationId, props.listed);
  const [compact, setCompact] = useState<CompactState>({ kind: "idle" });
  const { meter } = context;
  const nothingYet = context.runs === null || context.runs === 0;

  function compactNow(): void {
    const result = compactChat(session, session.sync.view(props.conversationId));

    setCompact(result.kind === "sent" ? { kind: "queued", runsBefore: context.runs } : result);
  }

  return (
    <DetailsSection title="Context">
      <div className="details-big">
        <span className="details-percent tabular">
          {meter.kind === "filled" ? `${meter.percent}%` : "—"}
        </span>
        <ContextBar meter={meter} />
        {meter.kind === "filled" && (
          <span className="details-faint tabular">
            {formatTokens(meter.used)} of {formatTokens(meter.window)}
          </span>
        )}
        {meter.kind === "used" && (
          <span className="details-faint tabular">{formatTokens(meter.used)} used</span>
        )}
      </div>
      {context.failed && <p className="details-faint">Couldn't load context use</p>}
      <div className="details-actions">
        <button
          type="button"
          className="button small"
          disabled={nothingYet}
          title={nothingYet ? "Nothing to compact yet" : "Runs after the current turn"}
          onClick={compactNow}
        >
          Compact now
        </button>
        {compact.kind === "queued" && compact.runsBefore === context.runs && (
          <span className="details-faint" role="status">
            Queued
          </span>
        )}
        {compact.kind === "failed" && (
          <span className="message-error" role="alert">
            {compact.message}
          </span>
        )}
      </div>
    </DetailsSection>
  );
}
