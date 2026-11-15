import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";

import type { Frame } from "../layout/canvas-layout.ts";
import {
  centerOf,
  fitAll,
  panBy,
  pinchView,
  revealFrame,
  zoomAbout,
  zoomStep,
  type Pinch,
  type Point,
  type Size,
  type View,
} from "./canvas-zoom.ts";

/* per chat, this session only */
const remembered = new Map<string, View>();

const HOME: View = { x: 0, y: 0, scale: 1 };

const REVEAL_MARGIN = 16;

export type ViewApi = {
  view: View;
  zoomAt(factor: number, at: Point): void;
  step(direction: 1 | -1): void;
  pan(dx: number, dy: number): void;
  pinch(from: Pinch, to: Pinch): void;
  fit(): void;
  actual(): void;
  reveal(frame: Frame): void;
};

/* fits once; later tiles never move it */
export function useCanvasView(key: string, board: Size, viewport: Size): ViewApi {
  const [stored, setStored] = useState<View | null>(() => remembered.get(key) ?? null);
  const view = stored ?? HOME;
  const latest = useRef({ view, board, viewport });

  useLayoutEffect(() => {
    latest.current = { view, board, viewport };
  });

  const commit = useCallback((next: View): void => {
    latest.current.view = next;
    setStored(next);
  }, []);

  useEffect(() => {
    if (stored !== null) {
      remembered.set(key, stored);
    }
  }, [key, stored]);

  if (stored === null && board.width > 0 && viewport.width > 0) {
    setStored(fitAll(board, viewport));
  }

  return useMemo(
    () => ({
      view,
      zoomAt: (factor, at) =>
        commit(zoomAbout(latest.current.view, latest.current.view.scale * factor, at)),
      step: (direction) =>
        commit(zoomStep(latest.current.view, direction, centerOf(latest.current.viewport))),
      pan: (dx, dy) => commit(panBy(latest.current.view, dx, dy)),
      pinch: (from, to) => commit(pinchView(latest.current.view, from, to)),
      fit: () => commit(fitAll(latest.current.board, latest.current.viewport)),
      actual: () => commit(zoomAbout(latest.current.view, 1, centerOf(latest.current.viewport))),
      reveal: (frame) =>
        commit(revealFrame(latest.current.view, frame, latest.current.viewport, REVEAL_MARGIN)),
    }),
    [view, commit],
  );
}
