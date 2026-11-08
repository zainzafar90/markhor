import { useState, type ReactElement } from "react";

import type { Reconciled } from "../../contract/conversation/reconcile-contract.ts";
import type { CommandStatus } from "../../contract/run/command-contract.ts";
import { useAppSession } from "../../app/app-context.tsx";
import { runRecoveryAction } from "./recovery-action.ts";
import { recoveryLines } from "../command-label/recovery-lines.ts";

type SendAgainState =
  | { kind: "idle" }
  | { kind: "working" }
  | { kind: "sent" }
  | { kind: "failed"; message: string };

function SendAgain(props: { commandId: string }): ReactElement {
  const session = useAppSession();
  const [state, setState] = useState<SendAgainState>({ kind: "idle" });

  async function sendAgain(): Promise<void> {
    setState({ kind: "working" });

    const outcome = await runRecoveryAction(() => session.api.sendAgain(props.commandId));

    setState(outcome.kind === "done" ? { kind: "sent" } : outcome);
  }

  return (
    <>
      <button
        type="button"
        className="button small"
        disabled={state.kind === "working" || state.kind === "sent"}
        onClick={() => void sendAgain()}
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
  recovery: Reconciled;
  commandId: string;
  status: CommandStatus;
}): ReactElement | null {
  const { outcome } = props.recovery;
  const lines = recoveryLines(props.recovery, props.status);

  if (lines.length === 0) {
    return null;
  }

  return (
    <div className="message-actions">
      {lines.map((line) => (
        <p key={line} className="message-hint">
          {line}
        </p>
      ))}
      {outcome === "not_started" && <SendAgain commandId={props.commandId} />}
    </div>
  );
}

export function RecoveryEvidence(props: { recovery: Reconciled | null }): ReactElement | null {
  if (props.recovery?.outcome !== "unknown") {
    return null;
  }

  return <p className="message-hint">Checked after the restart: {props.recovery.evidence}.</p>;
}
