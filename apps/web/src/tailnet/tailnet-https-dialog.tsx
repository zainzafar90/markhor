import type { ReactElement } from "react";

import { ModalDialog } from "../shell/modal-dialog.tsx";

/* says plainly what changes and what stays */
export function TailnetHttpsDialog(props: {
  address: string;
  pending: boolean;
  onConfirm(): void;
  onClose(): void;
}): ReactElement {
  return (
    <ModalDialog title="Turn on HTTPS" onClose={props.onClose}>
      <p className="modal-text">
        This server will also be reachable at {props.address} on your tailnet, over HTTPS.
      </p>
      <p className="modal-text modal-text-muted">
        The http address keeps working, and devices already paired keep working. Tailscale handles
        the certificate. Only devices on your tailnet can reach it. You can turn it off again here.
      </p>
      <div className="modal-actions">
        <button type="button" className="button" autoFocus onClick={props.onClose}>
          Cancel
        </button>
        <button
          type="button"
          className="button primary"
          disabled={props.pending}
          onClick={props.onConfirm}
        >
          {props.pending ? "Turning on…" : "Turn on HTTPS"}
        </button>
      </div>
    </ModalDialog>
  );
}
