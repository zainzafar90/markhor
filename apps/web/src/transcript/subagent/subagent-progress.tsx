import { useContext, useState, type ReactElement } from "react";

import type { SubagentFacts } from "../../contract/subagent/subagent-facts-contract.ts";
import { SubagentDialog } from "./subagent-dialog.tsx";
import { subagentHeadline } from "./subagent-headline.ts";
import { SubagentViewerContext } from "./subagent-viewer.tsx";

/* latest step in view, the rest folded */
export function SubagentProgress(props: {
  facts: SubagentFacts;
  blockId: string;
  runId: string | null;
  conversationId?: string;
}): ReactElement {
  const { facts } = props;
  const earlier = facts.steps.slice(0, -1);
  const openInHost = useContext(SubagentViewerContext);
  const [viewing, setViewing] = useState(false);

  return (
    <>
      <details className="subagent" data-status={facts.status}>
        <summary className="subagent-head">
          <span className="subagent-line">{subagentHeadline(facts)}</span>
          {facts.tool_uses > 0 && (
            <span className="subagent-count">
              {facts.tool_uses} {facts.tool_uses === 1 ? "tool" : "tools"}
            </span>
          )}
        </summary>
        <ol className="subagent-steps">
          {facts.summary !== undefined && <li className="subagent-summary">{facts.summary}</li>}
          {earlier.toReversed().map((step, index) => (
            <li key={`${index}-${step}`}>{step}</li>
          ))}
        </ol>
        {facts.steps.length > 0 && (
          <button
            type="button"
            className="link-button"
            onClick={() => (openInHost === null ? setViewing(true) : openInHost(props.blockId))}
          >
            View all steps
          </button>
        )}
      </details>
      {viewing && (
        <SubagentDialog
          facts={facts}
          runId={props.runId}
          conversationId={props.conversationId}
          onClose={() => setViewing(false)}
        />
      )}
    </>
  );
}
