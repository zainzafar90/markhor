import type { ReactElement } from "react";

import type { PrHeader } from "../../contract/git/pull-request-detail-contract.ts";
import { ModalDialog } from "../../shell/modal-dialog.tsx";
import { OPEN_CHAT_NOTE } from "./pr-open-chat.ts";
import { openChatPlan } from "./pr-open-chat-dialog-model.ts";

export function PrOpenChatDialog(props: {
  header: PrHeader;
  opening: boolean;
  failure: string | null;
  onOpen(): void;
  onClose(): void;
}): ReactElement {
  const plan = openChatPlan(props.header);
  /* closing mid-open would still select the new chat */
  const close = props.opening ? () => undefined : props.onClose;

  return (
    <ModalDialog title={plan.title} onClose={close}>
      <ul>
        {plan.facts.map((fact) => (
          <li key={fact}>{fact}</li>
        ))}
      </ul>
      <p className="panel-muted">{OPEN_CHAT_NOTE}</p>
      {plan.note && <p className="panel-muted">{plan.note}</p>}
      {props.failure && (
        <p className="form-error" role="alert">
          {props.failure}
        </p>
      )}
      <div className="modal-actions">
        <button type="button" className="button" disabled={props.opening} onClick={close}>
          Cancel
        </button>
        <button
          type="button"
          className="button primary"
          disabled={props.opening}
          onClick={props.onOpen}
        >
          {props.opening ? "Opening…" : "Open in a worktree"}
        </button>
      </div>
    </ModalDialog>
  );
}
