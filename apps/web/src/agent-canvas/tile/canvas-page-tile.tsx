import { memo, useEffect, useRef, type ReactElement } from "react";

import { PageFrame } from "../../agent-pages/page-frame.tsx";
import { usePageLink } from "../../agent-pages/link/use-page-link.ts";
import { PageStill } from "../../agent-show/page/show-page-still.tsx";
import { STILL_HEIGHT, STILL_WIDTH, stillScale } from "../../agent-show/page/show-page-scale.ts";
import { tileLabel } from "../canvas-text.ts";
import { TILE_W } from "../layout/canvas-layout.ts";
import type { CanvasItem } from "../layout/canvas-items.ts";
import type { TileMode } from "./canvas-live-state.ts";
import { CanvasLiveBar } from "./canvas-live-bar.tsx";
import "../../agent-pages/page-pane.css";
import "../../agent-show/page/show-page.css";

export type PageTileActions = {
  onPlay(path: string): void;
  onStop(): void;
  onFull(item: CanvasItem, title: string, opener: HTMLElement | null): void;
};

function Face(props: {
  item: CanvasItem;
  title: string;
  gone: boolean;
  still: ReactElement | false;
  onPlay(): void;
}): ReactElement {
  const { still, gone, title } = props;

  return (
    <button
      type="button"
      className="canvas-face"
      disabled={gone}
      aria-label={tileLabel(props.item, title, gone)}
      onClick={props.onPlay}
    >
      {still}
      {gone && <span className="canvas-note">not available</span>}
      {!gone && still === false && <span className="canvas-note">{title}</span>}
    </button>
  );
}

function LiveBox(props: { src: string; title: string }): ReactElement {
  const scale = stillScale(TILE_W) ?? 1;

  return (
    <div className="canvas-live-box">
      <div
        className="canvas-live-frame"
        style={{ width: STILL_WIDTH, height: STILL_HEIGHT, transform: `scale(${scale})` }}
      >
        <PageFrame src={props.src} title={props.title} reloads={0} />
      </div>
    </div>
  );
}

/* link when near; renewed only live */
export const CanvasPageTile = memo(function CanvasPageTile(props: {
  conversationId: string;
  item: CanvasItem;
  mode: TileMode;
  actions: PageTileActions;
}): ReactElement {
  const { conversationId, item, mode, actions } = props;
  const live = mode === "live";
  const group = useRef<HTMLDivElement>(null);
  const { state } = usePageLink(conversationId, item.path, mode !== "placeholder", live);
  const ready = state.kind === "ready";
  const title = ready && state.link.title !== "" ? state.link.title : item.name;
  const gone = state.kind === "failed";

  useEffect(() => {
    if (live) {
      group.current?.focus({ preventScroll: true });
    }
  }, [live]);

  if (live) {
    return (
      <>
        <div
          ref={group}
          className="canvas-live"
          role="group"
          tabIndex={-1}
          data-live=""
          aria-label={`${title}, playing`}
        >
          {ready && <LiveBox key={item.blockId} src={state.link.playUrl} title={title} />}
        </div>
        <CanvasLiveBar
          title={title}
          onStop={actions.onStop}
          onFull={(opener) => actions.onFull(item, title, opener)}
        />
      </>
    );
  }

  return (
    <>
      <Face
        item={item}
        title={title}
        gone={gone}
        still={
          mode === "still" && ready && <PageStill key={item.blockId} src={state.link.stillUrl} />
        }
        onPlay={() => actions.onPlay(item.path)}
      />
      <span className="canvas-caption">{title}</span>
    </>
  );
});
