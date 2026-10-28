import { useQuery } from "@tanstack/react-query";
import { useRef, useState, type ReactElement } from "react";

import { apiValue } from "../api/api-value.ts";
import { useAppSession } from "../app/app-context.tsx";
import type { FileText, RootId } from "../contract/folder-files-contract.ts";
import { canEdit, editNote } from "../file-editor/file-editor-reason.ts";
import { useEditorLaunch } from "../file-editor/use-editor-launch.ts";
import { isTouchOnly } from "../file-links/touch-device.ts";
import { copyLabel, type CopyResult } from "../markdown/markdown-copy.ts";
import { useFlag } from "../markdown/rich-flag-store.ts";
import { FLASH_MS, useFlash } from "../markdown/use-flash.ts";
import { copyText } from "../ui/browser-copy.ts";
import { insertPathMention, mentionPath, openInEditor } from "./file-actions.ts";
import { FileBody } from "./file-viewer-body.tsx";
import { FileImageView } from "./file-viewer-image.tsx";
import { fileTextKey } from "./file-read-keys.ts";
import { editorRef, positionLabel } from "./file-viewer-lines.ts";
import { viewerKind } from "./file-viewer-kind.ts";
import { FileMarkdownView } from "./file-viewer-markdown.tsx";
import { markdownSourceFlag } from "./file-viewer-md-source.ts";
import { useFolderListing } from "./use-folder-files.ts";
import { useChangedFiles } from "../file-tree/use-file-tree-changed.ts";
import { FileCacheStatus } from "./file-cache-status.tsx";

export type FileViewerContentProps = {
  envKey: string;
  conversationId: string;
  path: string;
  rootId?: RootId;
  /* one-based; absent opens at the top */
  line?: number | null;
  endLine?: number | null;
  column?: number | null;
  /* the dialog closes after an insert; the pane stays */
  onInserted?(): void;
  onDirtyChange?(dirty: boolean): void;
};

function FileTextBody(props: {
  file: FileText;
  kind: "markdown" | "text";
  source: boolean;
  conversationId: string;
  line: number | null;
  endLine: number | null;
}): ReactElement {
  if (props.kind === "markdown" && !props.source) {
    return <FileMarkdownView conversationId={props.conversationId} file={props.file} />;
  }

  return <FileBody file={props.file} line={props.line} endLine={props.endLine} />;
}

function viewerScroll(box: HTMLElement | null): number {
  return box?.querySelector(".file-viewer-code")?.scrollTop ?? 0;
}

/* read-only; the dialog and the Files tab both host it */
export function FileViewerContent(props: FileViewerContentProps): ReactElement {
  const session = useAppSession();
  const rootId = props.rootId ?? null;

  useChangedFiles(props.conversationId, props.path, rootId === null);
  const [copied, flashCopied] = useFlash<CopyResult>();
  const [editorNote, setEditorNote] = useState<string | null>(null);
  const body = useRef<HTMLDivElement>(null);
  const editor = useEditorLaunch(setEditorNote);
  const { root } = useFolderListing(props.conversationId, true, rootId);
  const kind = viewerKind(props.path);
  const showSource = useFlag(markdownSourceFlag);
  const line = props.line ?? null;
  const endLine = props.endLine ?? null;
  const file = useQuery({
    queryKey: fileTextKey(session.environment.key, props.conversationId, props.path, rootId),
    queryFn: () =>
      apiValue(session, session.api.readFile(props.conversationId, props.path, rootId)),
    enabled: kind !== "image",
    retry: false,
  });
  async function copyPath(): Promise<void> {
    flashCopied(await copyText(props.path), FLASH_MS);
  }

  function insert(): void {
    insertPathMention(props.conversationId, mentionPath(root, rootId, props.path), line);
    props.onInserted?.();
  }

  async function openEditor(): Promise<void> {
    setEditorNote(
      await openInEditor({
        session,
        envKey: props.envKey,
        conversationId: props.conversationId,
        rootId,
        root,
        ref: editorRef(props),
      }),
    );
  }

  const position = positionLabel(line, endLine);
  const editable = file.data !== undefined && canEdit(file.data.edit, kind);
  const exact = file.data?.exact ?? null;

  return (
    <>
      <div className="file-viewer-actions">
        {!isTouchOnly() && (
          <button
            type="button"
            className="button"
            disabled={root === null}
            onClick={() => void openEditor()}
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
        {editable && editor.launch === null && (
          <button
            type="button"
            className="button"
            disabled={editor.loading}
            onClick={() => void editor.start(viewerScroll(body.current))}
          >
            Edit
          </button>
        )}
        {kind === "markdown" && editor.launch === null && (
          <button
            type="button"
            className="button"
            aria-pressed={showSource}
            onClick={() => markdownSourceFlag.set(!showSource)}
          >
            {showSource ? "Rendered" : "Source"}
          </button>
        )}
        {position && <span className="file-viewer-position tabular">{position}</span>}
      </div>
      {editorNote && (
        <p className="panel-muted file-viewer-note" role="status">
          {editorNote}
        </p>
      )}
      {kind !== "image" && file.data && <FileCacheStatus updatedAt={file.dataUpdatedAt} />}
      {kind === "image" && (
        <FileImageView
          key={`${rootId ?? ""}:${props.path}`}
          conversationId={props.conversationId}
          path={props.path}
          rootId={rootId}
        />
      )}
      {kind !== "image" && file.isPending && <p className="modal-text">Loading…</p>}
      {kind !== "image" && file.error && (
        <p className="form-error" role="alert">
          {file.error.message}
        </p>
      )}
      {file.data && editNote(file.data.edit) !== null && (
        <p className="panel-muted file-viewer-note">{editNote(file.data.edit)}</p>
      )}
      {kind !== "image" && file.data && editor.launch !== null && exact !== null && (
        <editor.launch.Panel
          conversationId={props.conversationId}
          path={props.path}
          disk={{ text: file.data.text, hash: exact.hash }}
          initialScroll={editor.launch.scroll}
          onExit={editor.stop}
          onDirtyChange={props.onDirtyChange}
        />
      )}
      {kind !== "image" && file.data && editor.launch === null && (
        <div ref={body}>
          <FileTextBody
            file={file.data}
            kind={kind}
            source={showSource}
            conversationId={props.conversationId}
            line={line}
            endLine={endLine}
          />
        </div>
      )}
    </>
  );
}
