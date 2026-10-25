import { useQuery } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import { failureMessage } from "../api/zenro-api.ts";
import { AppSessionContext, useAppSession } from "../app/app-context.tsx";
import { insertIntoComposer } from "../composer/composer-insert.ts";
import type { FileText } from "../contract/folder-files-contract.ts";
import { envRootKey } from "../environments/env-query-keys.ts";
import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import { copyText } from "../file-links/copy-text.ts";
import { openFileInEditor } from "../file-links/editor-open.ts";
import { refLabel } from "../file-links/file-link-scan.ts";
import { isTouchOnly } from "../file-links/touch-device.ts";
import { deviceStorage } from "../markdown/code-run-setting.ts";
import { copyLabel, type CopyResult } from "../markdown/markdown-copy.ts";
import { FLASH_MS, useFlash } from "../markdown/use-flash.ts";
import { ModalDialog } from "../shell/modal-dialog.tsx";
import { FileBody } from "./file-viewer-body.tsx";
import { positionLabel } from "./file-viewer-lines.ts";
import { useFolderListing } from "./use-folder-files.ts";
import "../styles/file-viewer.css";

type FileViewerProps = {
  envKey: string;
  conversationId: string;
  path: string;
  /* one-based; absent opens at the top */
  line?: number | null;
  endLine?: number | null;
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
      <ScopedFileViewer
        key={`${props.envKey}:${props.conversationId}:${props.path}:${props.line ?? ""}`}
        {...props}
      />
    </AppSessionContext.Provider>
  );
}

function ScopedFileViewer(props: FileViewerProps): ReactElement {
  const session = useAppSession();
  const [copied, flashCopied] = useFlash<CopyResult>();
  const [editorNote, setEditorNote] = useState<string | null>(null);
  const { root } = useFolderListing(props.conversationId, true);
  const line = props.line ?? null;
  const endLine = props.endLine ?? null;
  const file = useQuery({
    queryKey: [...envRootKey(session.environment.key), "file", props.conversationId, props.path],
    queryFn: async (): Promise<FileText> => {
      const result = await session.api.readFile(props.conversationId, props.path);

      if (result.kind !== "ok") {
        throw new Error(failureMessage(result, session.reportUnauthorized));
      }

      return result.value;
    },
    retry: false,
  });

  async function copyPath(): Promise<void> {
    flashCopied(await copyText(props.path), FLASH_MS);
  }

  function insert(): void {
    insertIntoComposer(
      props.conversationId,
      `\`${refLabel({ path: props.path, line, endLine: null, column: null })}\``,
    );
    props.onClose();
  }

  async function openInEditor(): Promise<void> {
    setEditorNote(
      await openFileInEditor({
        envKey: props.envKey,
        root,
        ref: { path: props.path, line, endLine, column: null },
        storage: deviceStorage(),
        read: (path) => session.api.readFile(props.conversationId, path),
        navigate: (url) => window.location.assign(url),
        copy: copyText,
      }),
    );
  }

  const position = positionLabel(line, endLine);

  return (
    <ModalDialog title={props.path} onClose={props.onClose} wide>
      <div className="file-viewer-actions">
        {!isTouchOnly() && (
          <button
            type="button"
            className="button"
            disabled={root === null || !file.data}
            onClick={() => void openInEditor()}
          >
            Open in editor
          </button>
        )}
        <button type="button" className="button" onClick={() => void copyPath()}>
          <span aria-live="polite">{copied ? copyLabel(copied) : "Copy path"}</span>
        </button>
        <button type="button" className="button primary" onClick={insert}>
          Insert into message
        </button>
        {position && <span className="file-viewer-position tabular">{position}</span>}
      </div>
      {editorNote && (
        <p className="panel-muted file-viewer-note" role="status">
          {editorNote}
        </p>
      )}
      {file.isPending && <p className="modal-text">Loading…</p>}
      {file.error && (
        <p className="form-error" role="alert">
          {file.error.message}
        </p>
      )}
      {file.data && <FileBody file={file.data} line={line} endLine={endLine} />}
    </ModalDialog>
  );
}
