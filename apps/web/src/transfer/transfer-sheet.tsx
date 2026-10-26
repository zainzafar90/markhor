import type { ReactElement } from "react";

import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import { ModalDialog } from "../shell/modal-dialog.tsx";
import { moveChoices } from "./transfer-machines.ts";
import { TransferSheetBody } from "./transfer-sheet-body.tsx";
import "../styles/transfer.css";

export type TransferSheetProps = {
  conversationId: string;
  title: string;
  sourceEnvKey: string;
  /* move back: the target is fixed */
  fixedTargetKey: string | null;
  /* a move already running on the hub, from the chat's link */
  resume: string | null;
  onOpenChat(conversationId: string): void;
  onClose(): void;
};

function Unavailable(props: { message: string; onClose(): void }): ReactElement {
  return (
    <>
      <p role="note" className="transfer-why">
        {props.message}
      </p>
      <div className="modal-actions">
        <button type="button" className="button" onClick={props.onClose}>
          Close
        </button>
      </div>
    </>
  );
}

/* a sheet on a phone and a dialog on a desktop, both the same modal */
export function TransferSheet(props: TransferSheetProps): ReactElement {
  const environments = useEnvironments();
  const refs = environments.sessions.map((session) => session.environment);
  const choices = moveChoices(refs, props.sourceEnvKey);
  const hub = environments.sessions.find((session) => session.environment.current);
  const sourceSession = sessionFor(environments, props.sourceEnvKey);
  let body: ReactElement;

  if (choices.kind === "unavailable") {
    body = <Unavailable message={choices.reason} onClose={props.onClose} />;
  } else if (!hub || !sourceSession) {
    body = <Unavailable message="This server is no longer connected." onClose={props.onClose} />;
  } else {
    body = (
      <TransferSheetBody
        conversationId={props.conversationId}
        source={choices.source}
        targets={choices.targets}
        fixedTargetKey={props.fixedTargetKey}
        resume={props.resume}
        hub={hub}
        sourceSession={sourceSession}
        onOpenChat={props.onOpenChat}
        onClose={props.onClose}
      />
    );
  }

  return (
    <ModalDialog title="Move chat" wide onClose={props.onClose}>
      <div className="transfer-sheet">
        <p className="modal-text">
          “{props.title}” moves with its history and keeps going on the other machine.
        </p>
        {body}
      </div>
    </ModalDialog>
  );
}
