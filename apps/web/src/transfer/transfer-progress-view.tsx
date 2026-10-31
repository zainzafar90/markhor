import type { ReactElement } from "react";

import type { TransferView } from "../contract/transfer/transfer-contract.ts";
import { progressView } from "./transfer-progress.ts";

/* where the move stands; closing the sheet does not stop it */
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
