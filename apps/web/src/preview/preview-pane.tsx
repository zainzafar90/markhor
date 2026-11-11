import { useState, type ReactElement } from "react";

import type { PreviewPaneProps } from "./preview-pane-props.ts";
import "../styles/preview.css";
import { PanelClose } from "../shell/panel-close.tsx";
import { PanelTabStrip } from "../shell/panel-tabs.tsx";
import { usePanelWidth } from "../shell/use-shell-width.ts";
import { PreviewBar } from "./preview-bar.tsx";
import { PreviewOpening } from "./preview-opening.tsx";
import { PreviewFrame } from "./preview-frame.tsx";
import { useSearchEngine } from "./search/preview-search-store.ts";
import { submitTyped } from "./search/preview-search-submit.ts";
import { usePreviewWidth } from "./width/preview-width-store.ts";
import type { PreviewWidth } from "./preview-more-items.ts";
import { PreviewMoreMenu } from "./preview-more-menu.tsx";
import { addressText, stoppedText } from "./preview-outcome.ts";
import { PreviewServerList } from "./preview-server-list.tsx";
import { shellPreview } from "./preview-shell.ts";
import { usePreviewPane, type PreviewPaneState } from "./use-preview-pane.ts";

function openSearchTab(url: string): void {
  window.open(url, "_blank", "noopener,noreferrer");
}

function Notice(props: { children: string; alert?: boolean }): ReactElement {
  return (
    <p className="panel-muted preview-state" role={props.alert ? "alert" : "status"}>
      {props.children}
    </p>
  );
}

function Servers(props: { pane: PreviewPaneState }): ReactElement | null {
  const { pane } = props;

  if (pane.scan.isPending) {
    return null;
  }

  if (pane.scan.error) {
    return <Notice alert>{`Preview unavailable: ${pane.scan.error.message}`}</Notice>;
  }

  if (pane.scan.data.servers.gateway === "public_bind") {
    return <Notice>Preview is off while this server allows a public bind.</Notice>;
  }

  return <PreviewServerList servers={pane.scan.data.servers.servers} onOpen={pane.openServer} />;
}

function Stage(props: {
  pane: PreviewPaneState;
  width: PreviewWidth;
  onLoaded(url: string): void;
}): ReactElement | null {
  const { view } = props.pane.controls;

  switch (view.kind) {
    case "opening":
      return (
        <div className="preview-stage">
          <PreviewOpening port={view.port} />
        </div>
      );
    case "off":
      return <Notice>Preview is off while this server allows a public bind.</Notice>;
    case "failed":
      return (
        <>
          <Notice alert>{view.message}</Notice>
          <Servers pane={props.pane} />
        </>
      );
    case "confirm":
      return (
        <div className="preview-confirm" role="alertdialog" aria-label="Open this server">
          <span>{`Markhor did not start the server on ${view.port}. Open it anyway?`}</span>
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
          key={view.slot.slot}
          url={view.frame}
          port={view.slot.upstream_port}
          title={`${view.slot.label} preview on ${view.slot.upstream_port}`}
          width={props.width}
          onLoaded={props.onLoaded}
        />
      );
    case "idle":
      return <Servers pane={props.pane} />;
  }
}

export function PreviewPane(props: PreviewPaneProps): ReactElement {
  const pane = usePreviewPane(props.conversationId, props.intent, props.onIntentUsed, props.hidden);
  const initialWidth = usePreviewWidth();
  const engine = useSearchEngine();
  const [width, setWidth] = useState<PreviewWidth>(initialWidth);
  const [painted, setPainted] = useState<string | null>(null);
  const phone = usePanelWidth() === "phone";
  const { view } = pane.controls;
  const running = view.kind === "open";
  const loading =
    view.kind === "opening" || (running && pane.gone === null && painted !== view.frame);

  return (
    <aside className="diff-pane preview-pane" aria-label="Preview" hidden={props.hidden}>
      <header className="session-panel-head">
        <PanelTabStrip />
        <PanelClose />
      </header>
      <PreviewBar
        address={addressText(view)}
        loading={loading}
        running={running}
        phone={phone}
        canBack={pane.canBack}
        canForward={pane.canForward}
        onBack={pane.back}
        onForward={pane.forward}
        onGo={(text) => submitTyped(text, engine, pane.go, openSearchTab)}
        onReload={pane.reload}
        onOpenInTab={pane.openInTab}
        more={
          running && (
            <PreviewMoreMenu
              servers={pane.scan.data?.servers.servers ?? []}
              openPort={view.slot.upstream_port}
              width={width}
              phone={phone}
              canPopOut={shellPreview() !== null}
              onOpenServer={pane.openServer}
              onWidth={setWidth}
              onCopy={pane.copyAddress}
              onPopOut={pane.popOut}
              onClose={pane.closePreview}
            />
          )
        }
      />
      {pane.note && (
        <p className="preview-note" role="status">
          {pane.note}
        </p>
      )}
      <Stage
        pane={pane}
        width={width}
        onLoaded={(url) => {
          setPainted(url);
          pane.frameLoaded();
        }}
      />
    </aside>
  );
}
