import { useState, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { PanelCard } from "../git/panel-card.tsx";
import { compactChat } from "./compact-chat.ts";
import { ContextBar } from "./context-bar.tsx";
import { meterText } from "./context-meter-model.ts";
import { useChatContext } from "./use-chat-context.ts";

/* queued shows until the compaction run starts */
type CompactState =
  | { kind: "idle" }
  | { kind: "queued"; runsBefore: number | null }
  | { kind: "failed"; message: string };

/* session panel: fill, then the agent's own compaction */
export function ContextCard(props: { conversationId: string; listed: boolean }): ReactElement {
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
    <PanelCard
      title="Context"
      aside={
        <span className="context-card-aside">
          {meter.kind === "filled" && <span className="tabular">{meter.percent}%</span>}
          <ContextBar meter={meter} />
        </span>
      }
    >
      <p className="panel-line context-card-value tabular" data-unknown={meter.kind === "unknown"}>
        {context.failed ? "Couldn't load context use" : meterText(meter)}
      </p>
      <div className="context-card-actions">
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
          <span className="panel-muted" role="status">
            Queued
          </span>
        )}
        {compact.kind === "failed" && (
          <span className="message-error" role="alert">
            {compact.message}
          </span>
        )}
      </div>
    </PanelCard>
  );
}
