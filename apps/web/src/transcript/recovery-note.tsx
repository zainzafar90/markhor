import { useState, type ReactElement } from "react";

import type { ReconcileOutcome } from "../contract/reconcile-contract.ts";
import { useAppSession } from "../app/app-context.tsx";
import { sendRecoveredAgain, type SendAgainResult } from "./recovery-send-again.ts";
import type { RunRecovery } from "./transcript-recovery.ts";

export const RECOVERY_TEXT: Record<Exclude<ReconcileOutcome, "unknown">, string> = {
  not_started: "Never reached the agent (checked its history)",
  completed: "Finished while Zenro was down (recovered from the agent's history)",
  interrupted: "Stopped when Zenro restarted",
};

function SendAgain(props: { conversationId: string; text: string }): ReactElement {
  const session = useAppSession();
  const [state, setState] = useState<SendAgainResult | { kind: "idle" }>({ kind: "idle" });

  return (
    <>
      <button
        type="button"
        className="button small"
        disabled={state.kind === "sent"}
        onClick={() => setState(sendRecoveredAgain(session, props.conversationId, props.text))}
      >
        {state.kind === "sent" ? "Sent again" : "Send again"}
      </button>
      {state.kind === "failed" && (
        <span className="message-error" role="alert">
          {state.message}
        </span>
      )}
    </>
  );
}

export function RecoveryNote(props: {
  recovery: RunRecovery;
  conversationId: string;
  text: string;
}): ReactElement | null {
  const { outcome } = props.recovery;

  if (outcome === "unknown") {
    return null;
  }

  return (
    <div className="message-actions">
      <p className="message-hint">{RECOVERY_TEXT[outcome]}</p>
      {outcome === "not_started" && (
        <SendAgain conversationId={props.conversationId} text={props.text} />
      )}
    </div>
  );
}

export function RecoveryEvidence(props: {
  recovery: RunRecovery | undefined;
}): ReactElement | null {
  if (props.recovery?.outcome !== "unknown") {
    return null;
  }

  return <p className="message-hint">Checked after the restart: {props.recovery.evidence}.</p>;
}
