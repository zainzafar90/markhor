import { useState, type ReactElement } from "react";

import { AppSessionContext } from "../app/app-context.tsx";
import type { RootId } from "../contract/workspace/folder-files-contract.ts";
import { askToLeave } from "../file-editor/file-editor-leave.ts";
import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import { ModalDialog } from "../shell/modal-dialog.tsx";
import { FileViewerContent } from "./file-viewer-content.tsx";
import "../styles/file-viewer.css";

type FileViewerProps = {
  envKey: string;
  conversationId: string;
  path: string;
  /* null or absent: the chat folder */
  rootId?: RootId;
  /* one-based; absent opens at the top */
  line?: number | null;
  endLine?: number | null;
  column?: number | null;
  onClose(): void;
};

/* read-only; picks from go-to-file land here */
export function FileViewerDialog(props: FileViewerProps): ReactElement {
  const session = sessionFor(useEnvironments(), props.envKey);
  const [dirty, setDirty] = useState(false);

  function close(): void {
    void askToLeave().then((leave) => {
      if (leave) {
        props.onClose();
      }
    });
  }

  if (session === null) {
    return (
      <ModalDialog title={props.path} onClose={close}>
        <p className="form-error" role="alert">
          This server is no longer connected.
        </p>
      </ModalDialog>
    );
  }

  return (
    <AppSessionContext.Provider value={session}>
      <ModalDialog title={`${props.path}${dirty ? " · Unsaved changes" : ""}`} onClose={close} wide>
        <FileViewerContent
          key={`${props.envKey}:${props.conversationId}:${props.rootId ?? ""}:${props.path}:${props.line ?? ""}`}
          {...props}
          onInserted={props.onClose}
          onDirtyChange={setDirty}
        />
      </ModalDialog>
    </AppSessionContext.Provider>
  );
}
