import { useState, type ReactElement } from "react";

import type { ResolvedApprovalStatus } from "../contract/run/approval-contract.ts";
import { type ApprovalKind, firstLine } from "./approval-kind.ts";
import { ApprovalKindIcon } from "./approval-kind-icon.tsx";
import { approvalBodyText, approvalRowText } from "./approval-read-text.ts";
import { ApprovalSummary } from "./approval-summary.tsx";

/* click shows the summary again */
export function ApprovalAnsweredRow(props: {
  kind: ApprovalKind;
  toolName: string;
  summary: string;
  status: ResolvedApprovalStatus;
  label: string;
  approvalId: string;
}): ReactElement {
  const [open, setOpen] = useState(false);
  const target =
    firstLine(approvalRowText(props.kind, props.toolName, props.summary)) || props.toolName;

  return (
    <div className="agent-card-block">
      <section
        className={`approval-answered approval-${props.status}`}
        aria-label={`Approval for ${props.toolName}`}
        data-approval-id={props.approvalId}
      >
        <button
          type="button"
          className="approval-answered-row"
          aria-expanded={open}
          onClick={() => setOpen(!open)}
        >
          <ApprovalKindIcon kind={props.kind} />
          <span className="approval-answered-target">{target}</span>
          <span className="approval-answered-outcome">{props.label}</span>
        </button>
        {open && (
          <ApprovalSummary text={approvalBodyText(props.kind, props.toolName, props.summary)} />
        )}
      </section>
    </div>
  );
}
