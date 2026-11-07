import { useState, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { compactChat } from "../context/compact-chat.ts";
import { ContextBar } from "../context/context-bar.tsx";
import type { ContextMeter } from "../context/context-meter-model.ts";
import { useChatContext } from "../context/use-chat-context.ts";
import { barLevel, formatTokens, percentUsed } from "./context-format.ts";
import { DetailsFold } from "./details-fold.tsx";
import { DetailsUsageRows } from "./details-usage-rows.tsx";

type CompactState =
  | { kind: "idle" }
  | { kind: "queued"; runsBefore: number | null }
  | { kind: "failed"; message: string };

function Reading(props: { meter: ContextMeter }): ReactElement {
  const { meter } = props;

  if (meter.kind === "unknown") {
    return <p className="details-faint details-meter">Not reported yet</p>;
  }

  if (meter.kind === "used") {
    return <p className="details-meter tabular">{formatTokens(meter.used)} used</p>;
  }

  const { percent, label } = percentUsed(meter.used, meter.window);

  return (
    <>
      <p className="details-meter tabular">
        <span>{label}</span>
        <span className="details-meter-total">
          {formatTokens(meter.used)} / {formatTokens(meter.window)}
        </span>
      </p>
      <ContextBar meter={{ ...meter, percent, level: barLevel(percent) }} />
    </>
  );
}

export function DetailsContext(props: { conversationId: string; listed: boolean }): ReactElement {
  const session = useAppSession();
  const context = useChatContext(props.conversationId, props.listed);
  const [compact, setCompact] = useState<CompactState>({ kind: "idle" });
  const nothingYet = context.runs === null || context.runs === 0;

  function compactNow(): void {
    const result = compactChat(session, session.sync.view(props.conversationId));

    setCompact(result.kind === "sent" ? { kind: "queued", runsBefore: context.runs } : result);
  }

  return (
    <DetailsFold title="Context" storageKey="markhor.details.context-open" startOpen>
      <div>
        <Reading meter={context.meter} />
        <DetailsUsageRows counts={context.counts} />
        {context.failed && <p className="details-faint">Couldn't load context use</p>}
        <div className="details-context-foot">
          <span className="details-faint" role="status">
            {compact.kind === "queued" && compact.runsBefore === context.runs ? "Queued" : ""}
          </span>
          <button
            type="button"
            className="details-text-button"
            disabled={nothingYet}
            title={nothingYet ? "Nothing to compact yet" : "Runs after the current turn"}
            onClick={compactNow}
          >
            Compact
          </button>
        </div>
        {compact.kind === "failed" && (
          <p className="message-error" role="alert">
            {compact.message}
          </p>
        )}
      </div>
    </DetailsFold>
  );
}
