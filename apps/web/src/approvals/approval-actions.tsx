import type { ReactElement } from "react";

import type { Decision } from "../contract/run/approval-contract.ts";
import { useChatHarness } from "../steer/use-steer-turn.ts";
import type { ApprovalKind } from "./approval-kind.ts";
import { sessionLabel } from "./approval-session-label.ts";

type ButtonSpec = { decision: Decision; label: string; progress: string; key: string };

const DENY: ButtonSpec = { decision: "deny", label: "Deny", progress: "Denying…", key: "3" };

const SESSION: ButtonSpec = {
  decision: "allow_session",
  label: "Allow for session",
  progress: "Allowing…",
  key: "2",
};

const ALLOW: ButtonSpec = { decision: "allow", label: "Allow", progress: "Allowing…", key: "1" };

const KEEP_PLANNING: ButtonSpec = { ...DENY, label: "Keep planning", progress: "Sending…" };

const IMPLEMENT: ButtonSpec = { ...ALLOW, label: "Implement", progress: "Starting…" };

function DecisionButton(props: {
  spec: ButtonSpec;
  sending: Decision | null;
  onDecide(decision: Decision): void;
}): ReactElement {
  const { spec, sending } = props;
  const busy = sending === spec.decision;

  /* aria-disabled keeps keyboard focus on the button */
  return (
    <button
      type="button"
      className={`button approval-button${spec.decision === "allow" ? " primary" : ""}`}
      aria-disabled={sending !== null}
      aria-busy={busy}
      aria-keyshortcuts={spec.key}
      onClick={() => sending === null && props.onDecide(spec.decision)}
    >
      {busy && <span className="approval-spinner" aria-hidden="true" />}
      {busy ? spec.progress : spec.label}
      <kbd className="kbd" aria-hidden="true">
        {spec.key}
      </kbd>
    </button>
  );
}

/* deny, allow for session when offered, allow */
export function ApprovalActions(props: {
  sending: Decision | null;
  error: string | null;
  canAllowSession: boolean;
  kind: ApprovalKind;
  /* a plan asks to implement, not to allow */
  plan?: boolean;
  onDecide(decision: Decision): void;
}): ReactElement {
  const { sending, onDecide } = props;
  const session = { ...SESSION, label: sessionLabel(useChatHarness(), props.kind) };
  const specs = props.canAllowSession ? [DENY, session, ALLOW] : [DENY, ALLOW];
  const shown = props.plan === true ? [KEEP_PLANNING, IMPLEMENT] : specs;

  return (
    <>
      <div className="approval-actions agent-card-actions">
        {shown.map((spec) => (
          <DecisionButton key={spec.decision} spec={spec} sending={sending} onDecide={onDecide} />
        ))}
      </div>
      {props.error && (
        <p className="agent-card-note approval-error" role="alert">
          The answer was not sent: {props.error}. Try again.
        </p>
      )}
    </>
  );
}
