import { useEffect, useState, type ReactElement } from "react";

import type { Block } from "../contract/run/block-contract.ts";
import "../styles/agent-card.css";
import { planSource } from "../plans/plan-card-model.ts";
import { usePlanToolFor } from "../plans/use-plan-links.ts";
import { useOldestAwaiting } from "../transcript/view/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { ApprovalActions } from "./approval-actions.tsx";
import { ApprovalAnsweredRow } from "./approval-answered-row.tsx";
import { approvalCardView } from "./approval-card-state.ts";
import { approvalKind, approvalKindLabel } from "./approval-kind.ts";
import { ApprovalKindIcon } from "./approval-kind-icon.tsx";
import { approvalBodyText } from "./approval-read-text.ts";
import { ApprovalSummary } from "./approval-summary.tsx";
import { useApprovalDecision } from "./use-approval-decision.ts";
import { useApprovalKeys } from "./use-approval-keys.ts";

type ApprovalBlock = Extract<Block, { kind: "approval" }>;

/* text changes after mount so readers announce it */
function ApprovalLive(props: { active: boolean }): ReactElement {
  const [text, setText] = useState("");

  useEffect(() => {
    const frame = requestAnimationFrame(() => setText(props.active ? "Approval needed" : ""));

    return () => cancelAnimationFrame(frame);
  }, [props.active]);

  return (
    <span className="visually-hidden" aria-live="polite">
      {text}
    </span>
  );
}

export function ApprovalCard(props: {
  store: TranscriptStore;
  block: ApprovalBlock;
}): ReactElement {
  const { store, block } = props;
  const { local, decide } = useApprovalDecision(store, block.block_id, block.approval_id);
  const view = approvalCardView(block.status, local);
  const owner = useOldestAwaiting(store) === block.block_id;
  const kind = approvalKind(block.tool_name);
  const planTool = usePlanToolFor(store, block);
  const planOwns = planTool !== null && planSource(planTool).kind !== "none";
  const listening = owner && !planOwns && view.kind === "pending" && view.sending === null;

  useApprovalKeys(listening, { session: block.can_allow_session }, decide);

  if (planOwns) {
    return <></>;
  }

  if (view.kind === "resolved") {
    return (
      <ApprovalAnsweredRow
        kind={kind}
        toolName={block.tool_name}
        summary={block.summary}
        status={view.status}
        label={view.label}
        approvalId={block.approval_id}
      />
    );
  }

  return (
    <div className="agent-card-block">
      <section
        className="approval agent-card approval-pending agent-card-enter"
        aria-label={`Approval for ${block.tool_name}`}
        data-approval-id={block.approval_id}
      >
        <header className="approval-head agent-card-band">
          <span className="approval-kind">
            <ApprovalKindIcon kind={kind} />
            {approvalKindLabel(kind, block.tool_name)}
          </span>
          <span className="approval-state approval-state-pending">Waiting for you</span>
        </header>
        {block.origin !== undefined && (
          <p className="approval-origin">From sub-agent: {block.origin}</p>
        )}
        <ApprovalSummary text={approvalBodyText(kind, block.tool_name, block.summary)} />
        <ApprovalLive active={owner && view.kind === "pending"} />
        {view.kind === "pending" && (
          <ApprovalActions
            sending={view.sending}
            error={view.error}
            canAllowSession={block.can_allow_session}
            kind={kind}
            onDecide={decide}
          />
        )}
        {view.kind === "checking" && (
          <p className="agent-card-note" role="status">
            Checking the latest answer…
          </p>
        )}
      </section>
    </div>
  );
}
