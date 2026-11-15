import {
  useCallback,
  useEffect,
  useId,
  useMemo,
  useReducer,
  useRef,
  type FocusEvent,
  type KeyboardEvent,
  type PointerEvent,
  type ReactElement,
} from "react";

import { usePagePlayer } from "../../agent-pages/page-player-context.ts";
import { useLightbox } from "../../lightbox/chat/lightbox-context.ts";
import { pathItem } from "../../lightbox/items/lightbox-item.ts";
import { CANVAS_HELP } from "../canvas-text.ts";
import type { CanvasItem } from "../layout/canvas-items.ts";
import { layoutCanvas, tilesOf } from "../layout/canvas-layout.ts";
import { renderPaths } from "../layout/canvas-visible.ts";
import { IDLE, liveReducer } from "../tile/canvas-live-state.ts";
import { visibleRect } from "../view/canvas-zoom.ts";
import { useCanvasGestures } from "../view/use-canvas-gestures.ts";
import { useCanvasView } from "../view/use-canvas-view.ts";
import { useElementSize } from "../view/use-element-size.ts";
import { CanvasControls } from "./canvas-controls.tsx";
import { CanvasRow, type RowActions } from "./canvas-row.tsx";
import { useStableSet } from "./use-stable-set.ts";

function tileOf(target: EventTarget): string | null {
  return target instanceof Element
    ? (target.closest("[data-tile]")?.getAttribute("data-tile") ?? null)
    : null;
}

/* the board: one transformed element holding every tile */
export function CanvasSurface(props: {
  conversationId: string;
  items: readonly CanvasItem[];
}): ReactElement {
  const { conversationId, items } = props;
  const layout = useMemo(() => layoutCanvas(items), [items]);
  const tiles = useMemo(() => tilesOf(layout), [layout]);
  const viewport = useRef<HTMLDivElement>(null);
  const board = useRef<HTMLDivElement>(null);
  const help = useId();
  const size = useElementSize(viewport);
  const api = useCanvasView(conversationId, layout, size);
  const gestures = useCanvasGestures(viewport, api);
  const [live, dispatch] = useReducer(liveReducer, IDLE);
  const lightbox = useLightbox();
  const player = usePagePlayer();
  const { view } = api;
  const rendered = useStableSet(renderPaths(tiles, visibleRect(view, size)));

  useEffect(() => {
    dispatch({ kind: "prune", paths: new Set(items.map((item) => item.path)) });
  }, [items]);

  useEffect(() => {
    if (live.back === null) {
      return;
    }

    const selector = `[data-tile="${CSS.escape(live.back)}"] .canvas-face`;

    board.current?.querySelector<HTMLElement>(selector)?.focus({ preventScroll: true });
    dispatch({ kind: "focused" });
  }, [live.back]);

  const actions = useMemo<RowActions>(
    () => ({
      onPlay: (path) => dispatch({ kind: "play", path }),
      onStop: () => dispatch({ kind: "stop" }),
      onImage: (path) => lightbox.open(pathItem(path)),
      onFull: (item, title, opener) =>
        player?.play({ conversationId, path: item.path, name: item.name, title }, opener),
    }),
    [lightbox, player, conversationId],
  );

  const pressOutside = useCallback(
    (event: PointerEvent): void => {
      const inside =
        event.target instanceof Element && event.target.closest("[data-live], .canvas-live-bar");

      if (live.path !== null && !inside) {
        dispatch({ kind: "stop" });
        dispatch({ kind: "focused" });
      }
    },
    [live.path],
  );

  function onKeyDown(event: KeyboardEvent<HTMLElement>): void {
    if (event.key === "Escape" && live.path !== null) {
      event.preventDefault();
      event.stopPropagation();
      dispatch({ kind: "stop" });
      return;
    }

    gestures.onKeyDown(event);
  }

  function onFocus(event: FocusEvent<HTMLElement>): void {
    const path = tileOf(event.target);
    const frame = tiles.find((tile) => tile.item.path === path)?.frame;

    if (frame !== undefined && event.target.matches(":focus-visible")) {
      api.reveal(frame);
    }
  }

  return (
    <div className="canvas-stage">
      <div
        ref={viewport}
        className="canvas-viewport"
        role="region"
        aria-label="Canvas"
        aria-describedby={help}
        tabIndex={0}
        onPointerDownCapture={pressOutside}
        onPointerDown={gestures.onPointerDown}
        onPointerMove={gestures.onPointerMove}
        onPointerUp={gestures.onPointerEnd}
        onPointerCancel={gestures.onPointerEnd}
        onClickCapture={gestures.onClickCapture}
        onKeyDown={onKeyDown}
        onFocus={onFocus}
      >
        <div
          ref={board}
          className="canvas-board"
          style={{
            width: layout.width,
            height: layout.height,
            transform: `translate3d(${view.x}px, ${view.y}px, 0) scale(${view.scale})`,
          }}
        >
          {layout.rows.map((row) => (
            <CanvasRow
              key={row.turn}
              row={row}
              width={layout.width}
              conversationId={conversationId}
              live={live}
              rendered={rendered}
              actions={actions}
            />
          ))}
        </div>
      </div>
      <p id={help} className="visually-hidden">
        {CANVAS_HELP}
      </p>
      <CanvasControls api={api} />
    </div>
  );
}
