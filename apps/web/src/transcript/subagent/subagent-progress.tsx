import type { ReactElement } from "react";

import type { SubagentFacts } from "../../contract/subagent/subagent-facts-contract.ts";
import { subagentHeadline } from "./subagent-headline.ts";

/* latest step in view, the rest folded */
export function SubagentProgress(props: { facts: SubagentFacts }): ReactElement {
  const { facts } = props;
  const earlier = facts.steps.slice(0, -1);

  return (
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
    </details>
  );
}
