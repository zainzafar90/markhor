import { useState, type ReactElement } from "react";

import "../styles/preview.css";
import { usePanelWidth } from "../shell/use-shell-width.ts";
import { PreviewBar, type PreviewWidth } from "./preview-bar.tsx";
import { PreviewChips } from "./preview-chips.tsx";
import { PreviewFrame } from "./preview-frame.tsx";
import { stoppedText } from "./preview-outcome.ts";
import { shellPreview } from "./preview-shell.ts";
import { usePreviewPane, type PreviewPaneState } from "./use-preview-pane.ts";

function Notice(props: { children: string; alert?: boolean }): ReactElement {
  return (
    <p className="panel-muted preview-state" role={props.alert ? "alert" : "status"}>
      {props.children}
    </p>
  );
}

function Stage(props: { pane: PreviewPaneState; width: PreviewWidth }): ReactElement | null {
  const { view } = props.pane.controls;

  switch (view.kind) {
    case "opening":
      return <Notice>{`Opening ${view.port}…`}</Notice>;
    case "off":
      return <Notice>Preview is off while this server allows a public bind.</Notice>;
    case "failed":
      return <Notice alert>{view.message}</Notice>;
    case "confirm":
      return (
        <div className="preview-confirm" role="alertdialog" aria-label="Open this server">
          <span>{`Zenro did not start the server on ${view.port}. Open it anyway?`}</span>
          <button type="button" className="button small" onClick={props.pane.confirmPending}>
            Open
          </button>
        </div>
      );
    case "open":
      return props.pane.gone ? (
        <div className="preview-confirm" role="alert">
          <span>{stoppedText(props.pane.gone)}</span>
          <button type="button" className="button small" onClick={props.pane.retry}>
            Retry
          </button>
        </div>
      ) : (
        <PreviewFrame
          url={view.frame}
          title={`${view.slot.label} preview on ${view.slot.upstream_port}`}
          width={props.width}
          shown={view.shown}
        />
      );
    case "idle":
      return null;
  }
}

function Servers(props: { pane: PreviewPaneState }): ReactElement {
  const { pane } = props;
  const view = pane.controls.view;

  if (pane.scan.isPending) {
    return <Notice>Looking for dev servers…</Notice>;
  }

  if (pane.scan.error) {
    return <Notice alert>{`Preview unavailable: ${pane.scan.error.message}`}</Notice>;
  }

  if (pane.scan.data.servers.gateway === "public_bind") {
    return <Notice>Preview is off while this server allows a public bind.</Notice>;
  }

  return (
    <PreviewChips
      servers={pane.scan.data.servers.servers}
      openPort={view.kind === "open" ? view.slot.upstream_port : null}
      busy={view.kind === "opening"}
      onOpen={pane.openServer}
    />
  );
}

/* a dev server this chat started, shown beside the chat through its own gateway origin */
export function PreviewPane(props: {
  conversationId: string;
  intent: string | null;
  onIntentUsed(): void;
  onBack(): void;
}): ReactElement {
  const pane = usePreviewPane(props.conversationId, props.intent, props.onIntentUsed);
  const [width, setWidth] = useState<PreviewWidth>("full");
  const phone = usePanelWidth() === "phone";
  const running = pane.controls.view.kind === "open";

  return (
    <aside className="diff-pane preview-pane" aria-label="Preview">
      <header className="session-panel-head">
        <button type="button" className="button small quiet" onClick={props.onBack}>
          ← Session
        </button>
        <h2 className="label">Preview</h2>
      </header>
      <Servers pane={pane} />
      <PreviewBar
        running={running}
        phone={phone}
        canPopOut={shellPreview() !== null}
        width={width}
        onWidth={setWidth}
        onGo={pane.go}
        onReload={pane.reload}
        onCopy={pane.copyAddress}
        onOpenInTab={pane.openInTab}
        onPopOut={pane.popOut}
        onClose={pane.closePreview}
      />
      {pane.note && (
        <p className="preview-note" role="status">
          {pane.note}
        </p>
      )}
      <Stage pane={pane} width={width} />
    </aside>
  );
}
