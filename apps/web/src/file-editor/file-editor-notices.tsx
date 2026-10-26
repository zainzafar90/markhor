import type { ReactElement } from "react";

import type { DraftOffer } from "./file-editor-draft.ts";

function clock(at: number): string {
  return new Date(at).toLocaleTimeString([], { hour: "numeric", minute: "2-digit" });
}

export function FileEditorNotices(props: {
  running: boolean;
  failure: string | null;
  offer: DraftOffer | null;
  asking: boolean;
  onRestore(text: string, fileChanged: boolean): void;
  onDismissOffer(): void;
  onSaveFirst(): void;
  onDiscard(): void;
  onKeep(): void;
}): ReactElement {
  const { offer } = props;

  return (
    <>
      {props.running && (
        <p className="panel-muted file-viewer-note" role="status">
          The agent is working here. It may change this file too.
        </p>
      )}
      {props.failure !== null && (
        <p className="form-error" role="alert">
          {props.failure}
        </p>
      )}
      {offer !== null && (
        <div className="fe-notice" role="status">
          <p>
            Restore unsaved changes from {clock(offer.draft.savedAt)}?
            {offer.fileChanged && " The file changed on disk since then."}
          </p>
          <div className="fe-notice-actions">
            <button
              type="button"
              className="button primary"
              onClick={() => props.onRestore(offer.draft.text, offer.fileChanged)}
            >
              Restore
            </button>
            <button type="button" className="button" onClick={props.onDismissOffer}>
              Discard
            </button>
          </div>
        </div>
      )}
      {props.asking && (
        <div className="fe-notice" role="alertdialog" aria-label="Unsaved changes">
          <p>You have unsaved changes.</p>
          <div className="fe-notice-actions">
            <button type="button" className="button primary" onClick={props.onSaveFirst}>
              Save
            </button>
            <button type="button" className="button" onClick={props.onDiscard}>
              Discard
            </button>
            <button type="button" className="button" onClick={props.onKeep} autoFocus>
              Keep editing
            </button>
          </div>
        </div>
      )}
    </>
  );
}
