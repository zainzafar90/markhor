import type { ReactElement } from "react";

import { BackIcon } from "../art/icon.tsx";
import type { RootId } from "../contract/workspace/folder-files-contract.ts";
import { FileViewerContent } from "../files/file-viewer-content.tsx";

export function FileTreeViewer(props: {
  envKey: string;
  conversationId: string;
  rootId: RootId;
  /* null: nothing picked yet */
  openPath: string | null;
  dirty: boolean;
  onBack(): void;
  onDirtyChange(dirty: boolean): void;
}): ReactElement {
  const { openPath, rootId } = props;

  if (openPath === null) {
    return (
      <section className="file-tree-view" aria-label="File">
        <p className="panel-muted file-tree-empty">Pick a file to read it here.</p>
      </section>
    );
  }

  return (
    <section className="file-tree-view" aria-label="File">
      <div className="file-tree-view-head">
        <button type="button" className="button small quiet file-tree-back" onClick={props.onBack}>
          <BackIcon size={12} /> Files
        </button>
        <span className="file-tree-view-path">
          {openPath}
          {props.dirty && <span className="fe-dot" role="img" aria-label="Unsaved changes" />}
        </span>
      </div>
      <FileViewerContent
        key={`${rootId ?? ""}:${openPath}`}
        envKey={props.envKey}
        conversationId={props.conversationId}
        path={openPath}
        rootId={rootId}
        onDirtyChange={props.onDirtyChange}
      />
    </section>
  );
}
