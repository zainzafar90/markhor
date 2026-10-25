import { useQuery } from "@tanstack/react-query";
import { useMemo, type ReactElement } from "react";

import { failureMessage } from "../api/zenro-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import { insertIntoComposer } from "../composer/composer-insert.ts";
import type { FileText } from "../contract/folder-files-contract.ts";
import { envRootKey } from "../environments/env-query-keys.ts";
import { CodeLines } from "../markdown/markdown-code-view.tsx";
import { copyCode, copyLabel, type CopyResult } from "../markdown/markdown-copy.ts";
import { highlightLines } from "../markdown/markdown-highlight.ts";
import { FLASH_MS, useFlash } from "../markdown/use-flash.ts";
import { ModalDialog } from "../shell/modal-dialog.tsx";
import { fileLanguage } from "./file-items.ts";
import "../styles/file-viewer.css";

function FileBody(props: { file: FileText }): ReactElement {
  const { file } = props;
  const lines = useMemo(
    () => highlightLines(file.text, fileLanguage(file.path)),
    [file.text, file.path],
  );

  return (
    <>
      {file.truncated && (
        <p className="panel-muted file-viewer-note">
          Showing the first {file.text.length.toLocaleString()} of {file.size.toLocaleString()}{" "}
          bytes.
        </p>
      )}
      <figure className="md-code file-viewer-code">
        <pre className="md-code-pre">
          <code>
            <CodeLines lines={lines} />
          </code>
        </pre>
      </figure>
    </>
  );
}

/* read-only; picks from go-to-file land here */
export function FileViewerDialog(props: {
  conversationId: string;
  path: string;
  onClose(): void;
}): ReactElement {
  const session = useAppSession();
  const [copied, flashCopied] = useFlash<CopyResult>();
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
    const clipboard: Clipboard | undefined = navigator.clipboard;
    const result = await copyCode(props.path, {
      secure: window.isSecureContext,
      writeText: clipboard ? (text) => clipboard.writeText(text) : null,
      selectText: () => false,
    });

    flashCopied(result, FLASH_MS);
  }

  function insert(): void {
    insertIntoComposer(props.conversationId, `\`${props.path}\``);
    props.onClose();
  }

  return (
    <ModalDialog title={props.path} onClose={props.onClose} wide>
      <div className="file-viewer-actions">
        <button type="button" className="button" onClick={() => void copyPath()}>
          <span aria-live="polite">{copied ? copyLabel(copied) : "Copy path"}</span>
        </button>
        <button type="button" className="button primary" onClick={insert}>
          Insert into message
        </button>
      </div>
      {file.isPending && <p className="modal-text">Loading…</p>}
      {file.error && (
        <p className="form-error" role="alert">
          {file.error.message}
        </p>
      )}
      {file.data && <FileBody file={file.data} />}
    </ModalDialog>
  );
}
