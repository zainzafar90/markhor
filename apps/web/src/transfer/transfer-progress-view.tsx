import { useState, type ReactElement } from "react";

import type { TransferView } from "../contract/transfer/transfer-contract.ts";
import { progressView } from "./transfer-progress.ts";

/* closing the sheet does not stop the move */
export function TransferProgressView(props: {
  view: TransferView;
  targetName: string;
  problem: string | null;
  onOpen(): void;
  onTryAgain(): void;
  onCancel(): void;
}): ReactElement {
  const progress = progressView(props.view, props.targetName);
  const failed = progress.tone === "failed";

  return (
    <div className="transfer-progress" data-tone={progress.tone}>
      <p role={failed ? "alert" : "status"} className="transfer-progress-text">
        {progress.text}
        {progress.action === "open" && (
          <>
            {" · "}
            <button type="button" className="link-button" onClick={props.onOpen}>
              Open
            </button>
          </>
        )}
        {progress.action === "cancel" && (
          <>
            {" · "}
            <button type="button" className="link-button" onClick={props.onCancel}>
              Cancel
            </button>
          </>
        )}
      </p>
      {props.view.state === "unknown" && props.view.reason !== null && (
        <p className="transfer-progress-note">{props.view.reason}</p>
      )}
      {props.problem !== null && (
        <p className="form-error" role="alert">
          {props.problem}
        </p>
      )}
      {progress.action === "try-again" && (
        <div className="modal-actions">
          <button type="button" className="button primary" onClick={props.onTryAgain}>
            Try again
          </button>
        </div>
      )}
    </div>
  );
}

/* no force unlock; hub verifies target first */
export function TransferRecoveryView(props: {
  note: string;
  onResolve(): void;
  onCancel(): void;
}): ReactElement {
  const [confirming, setConfirming] = useState(false);

  return (
    <div className="transfer-progress" data-tone="waiting">
      <p role="alert" className="transfer-progress-text">
        This move did not finish. The chat stays locked and nothing is lost.
      </p>
      <p className="transfer-progress-note">{props.note}</p>
      {confirming ? (
        <>
          <p className="transfer-progress-note">
            Cancelling removes the partial copy once the other machine confirms it never finished,
            then unlocks this chat. If it cannot be reached, the chat stays locked.
          </p>
          <div className="modal-actions">
            <button type="button" className="button" onClick={() => setConfirming(false)}>
              Keep waiting
            </button>
            <button type="button" className="button primary" onClick={props.onCancel}>
              Cancel move
            </button>
          </div>
        </>
      ) : (
        <div className="modal-actions">
          <button type="button" className="button" onClick={() => setConfirming(true)}>
            Cancel move
          </button>
          <button type="button" className="button primary" onClick={props.onResolve}>
            Ask again
          </button>
        </div>
      )}
    </div>
  );
}
