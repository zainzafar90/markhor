import type { ReactElement } from "react";

import { ModalDialog } from "../shell/modal-dialog.tsx";

/* says exactly what goes and what stays */
export function ServerRemoveDialog(props: {
  name: string;
  pending: boolean;
  onConfirm(): void;
  onClose(): void;
}): ReactElement {
  return (
    <ModalDialog title="Remove server" onClose={props.onClose}>
      <p className="modal-text">Remove {props.name} from this device?</p>
      <p className="modal-text modal-text-muted">
        This forgets its pairing, its token, and the chats and drafts cached here. The server and
        its chats are untouched, and you can pair it again with a new link. Switch it off instead to
        keep it saved.
      </p>
      <div className="modal-actions">
        <button type="button" className="button" autoFocus onClick={props.onClose}>
          Keep it
        </button>
        <button
          type="button"
          className="button danger"
          disabled={props.pending}
          onClick={props.onConfirm}
        >
          {props.pending ? "Removing…" : "Remove from this device"}
        </button>
      </div>
    </ModalDialog>
  );
}
