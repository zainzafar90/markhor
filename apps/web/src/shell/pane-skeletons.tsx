import type { ReactElement } from "react";

import { ModalDialog } from "./modal-dialog.tsx";
import { PanelClose } from "./panel-close.tsx";
import { PanelTabStrip } from "./panel-tabs.tsx";
import "../styles/pane-skeletons.css";

const WIDTHS = [62, 44, 78, 36, 70, 52, 84, 40, 66, 48, 74, 58] as const;

function Bars(props: { count: number; indent?: boolean }): ReactElement {
  return (
    <div className="skeleton-bars" aria-hidden="true">
      {WIDTHS.slice(0, props.count).map((width, index) => (
        <span
          key={index}
          className="skeleton-bar"
          style={{
            width: `${width}%`,
            marginInlineStart: props.indent && index % 3 === 1 ? "var(--space-4)" : undefined,
          }}
        />
      ))}
    </div>
  );
}

function Frame(props: { label: string; children: ReactElement }): ReactElement {
  return (
    <aside className="diff-pane" aria-label={props.label} aria-busy="true">
      <header className="session-panel-head">
        <PanelTabStrip />
        <PanelClose />
      </header>
      {props.children}
    </aside>
  );
}

export function FileTreeSkeleton(): ReactElement {
  return (
    <Frame label="Files">
      <div className="file-tree-body">
        <section className="file-tree-side" aria-label="File tree">
          <Bars count={12} indent />
        </section>
        <section className="file-tree-view" aria-label="File" />
      </div>
    </Frame>
  );
}

export function DiffSkeleton(): ReactElement {
  return (
    <Frame label="Diff">
      <Bars count={9} />
    </Frame>
  );
}

export function PreviewSkeleton(props: { hidden: boolean }): ReactElement {
  return (
    <aside
      className="diff-pane preview-pane"
      aria-label="Preview"
      aria-busy="true"
      hidden={props.hidden}
    >
      <header className="session-panel-head">
        <PanelTabStrip />
        <PanelClose />
      </header>
      <div className="skeleton-address" aria-hidden="true">
        <span className="skeleton-bar" />
      </div>
      <div className="pane-progress" aria-hidden="true" />
      <div className="preview-stage" />
    </aside>
  );
}

export function FileViewerSkeleton(props: { path: string; onClose(): void }): ReactElement {
  return (
    <ModalDialog title={props.path} onClose={props.onClose} wide>
      <div className="skeleton-viewer" aria-busy="true">
        <Bars count={12} />
      </div>
    </ModalDialog>
  );
}
