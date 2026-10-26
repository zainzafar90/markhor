import type { ReactElement } from "react";

import { AppSessionContext } from "../app/app-context.tsx";
import type { RootId } from "../contract/folder-files-contract.ts";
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

  if (session === null) {
    return (
      <ModalDialog title={props.path} onClose={props.onClose}>
        <p className="form-error" role="alert">
          This server is no longer connected.
        </p>
      </ModalDialog>
    );
  }

  return (
    <AppSessionContext.Provider value={session}>
      <ModalDialog title={props.path} onClose={props.onClose} wide>
        <FileViewerContent
          key={`${props.envKey}:${props.conversationId}:${props.rootId ?? ""}:${props.path}:${props.line ?? ""}`}
          {...props}
          onInserted={props.onClose}
        />
      </ModalDialog>
    </AppSessionContext.Provider>
  );
}
