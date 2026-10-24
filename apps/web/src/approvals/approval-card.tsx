import { useEffect, useState, type ReactElement } from "react";

import type { Block } from "../contract/block-contract.ts";
import type { Decision } from "../contract/approval-contract.ts";
import "../styles/agent-card.css";
import { useNewestAwaiting } from "../transcript/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { approvalCardView, type ApprovalCardView } from "./approval-card-state.ts";
import { useApprovalDecision } from "./use-approval-decision.ts";

type ApprovalBlock = Extract<Block, { kind: "approval" }>;

const SUMMARY_LINES = 12;

function ApprovalSummary(props: { text: string }): ReactElement {
  const [open, setOpen] = useState(false);
  const lines = props.text.split("\n");
  const long = lines.length > SUMMARY_LINES;
  const shown = long && !open ? lines.slice(0, SUMMARY_LINES).join("\n") : props.text;

  return (
    <>
      <pre className="approval-summary">{shown}</pre>
      {long && (
        <button
          type="button"
          className="link-button approval-more"
          aria-expanded={open}
          onClick={() => setOpen(!open)}
        >
          {open ? "Show less" : `Show all ${lines.length} lines`}
        </button>
      )}
    </>
  );
}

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

function DecisionButton(props: {
  decision: Decision;
  sending: Decision | null;
  onDecide(decision: Decision): void;
}): ReactElement {
  const { decision, sending } = props;
  const busy = sending === decision;
  const label = decision === "allow" ? "Allow" : "Deny";
  const progress = decision === "allow" ? "Allowing…" : "Denying…";

  /* aria-disabled keeps keyboard focus on the button */
  return (
    <button
      type="button"
      className={`button approval-button${decision === "allow" ? " primary" : ""}`}
      aria-disabled={sending !== null}
      aria-busy={busy}
      onClick={() => sending === null && props.onDecide(decision)}
    >
      {busy && <span className="approval-spinner" aria-hidden="true" />}
      {busy ? progress : label}
    </button>
  );
}

function ApprovalActions(props: {
  view: Extract<ApprovalCardView, { kind: "pending" }>;
  onDecide(decision: Decision): void;
}): ReactElement {
  const { sending, error } = props.view;

  return (
    <>
      <div className="approval-actions agent-card-actions">
        <DecisionButton decision="deny" sending={sending} onDecide={props.onDecide} />
        <DecisionButton decision="allow" sending={sending} onDecide={props.onDecide} />
      </div>
      {error && (
        <p className="agent-card-note approval-error" role="alert">
          The answer was not sent: {error}. Try again.
        </p>
      )}
    </>
  );
}

export function ApprovalCard(props: {
  store: TranscriptStore;
  block: ApprovalBlock;
}): ReactElement {
  const { store, block } = props;
  const { local, decide } = useApprovalDecision(store, block.block_id, block.approval_id);
  const view = approvalCardView(block.status, local);
  const newest = useNewestAwaiting(store) === block.block_id;
  const tone = view.kind === "resolved" ? view.status : "pending";
  const enter = view.kind === "pending" ? " agent-card-enter" : "";

  return (
    <div className="agent-card-block">
      <section
        className={`approval agent-card approval-${tone}${enter}`}
        aria-label={`Approval for ${block.tool_name}`}
        data-approval-id={block.approval_id}
      >
        <header className="approval-head agent-card-band">
          <span className="approval-tool">{block.tool_name}</span>
          <span className={`approval-state approval-state-${tone}`}>
            {view.kind === "resolved" ? view.label : "Approval needed"}
          </span>
        </header>
        <ApprovalSummary text={block.summary} />
        <ApprovalLive active={newest && view.kind === "pending"} />
        {view.kind === "pending" && <ApprovalActions view={view} onDecide={decide} />}
        {view.kind === "checking" && (
          <p className="agent-card-note" role="status">
            Checking the latest answer…
          </p>
        )}
      </section>
      {view.kind === "pending" && <span className="attention-pill">Needs your approval</span>}
    </div>
  );
}
