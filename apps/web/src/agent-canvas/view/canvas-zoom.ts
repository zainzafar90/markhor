import type { Frame } from "../layout/canvas-layout.ts";

/* screen = board * scale + (x, y) */
export type View = { x: number; y: number; scale: number };

export type Point = { x: number; y: number };

export type Size = { width: number; height: number };

export const MIN_SCALE = 0.25;
export const MAX_SCALE = 2;
export const ZOOM_STEP = 1.25;

export function clampScale(scale: number): number {
  return Math.min(MAX_SCALE, Math.max(MIN_SCALE, scale));
}

/* the board point under `at` stays under it */
export function zoomAbout(view: View, wanted: number, at: Point): View {
  const scale = clampScale(wanted);
  const ratio = scale / view.scale;

  return { scale, x: at.x - (at.x - view.x) * ratio, y: at.y - (at.y - view.y) * ratio };
}

export function panBy(view: View, dx: number, dy: number): View {
  return { ...view, x: view.x + dx, y: view.y + dy };
}

export function centerOf(viewport: Size): Point {
  return { x: viewport.width / 2, y: viewport.height / 2 };
}

export function zoomStep(view: View, direction: 1 | -1, at: Point): View {
  return zoomAbout(view, view.scale * ZOOM_STEP ** direction, at);
}

function centered(room: number, content: number): number {
  return room > content ? (room - content) / 2 : 0;
}

/* everything in view; never larger than 100% */
export function fitAll(board: Size, viewport: Size): View {
  if (board.width <= 0 || board.height <= 0 || viewport.width <= 0 || viewport.height <= 0) {
    return { x: 0, y: 0, scale: 1 };
  }

  const scale = Math.min(
    1,
    clampScale(Math.min(viewport.width / board.width, viewport.height / board.height)),
  );

  return {
    scale,
    x: centered(viewport.width, board.width * scale),
    y: centered(viewport.height, board.height * scale),
  };
}

/* the board rectangle on screen now */
export function visibleRect(view: View, viewport: Size): Frame {
  return {
    x: -view.x / view.scale,
    y: -view.y / view.scale,
    w: viewport.width / view.scale,
    h: viewport.height / view.scale,
  };
}

function nudge(start: number, size: number, room: number, margin: number): number {
  if (start < margin) {
    return margin - start;
  }

  return start + size > room - margin ? room - margin - (start + size) : 0;
}

/* smallest pan that brings a tile fully on screen, if it fits */
export function revealFrame(view: View, frame: Frame, viewport: Size, margin: number): View {
  const left = frame.x * view.scale + view.x;
  const top = frame.y * view.scale + view.y;

  return panBy(
    view,
    nudge(left, frame.w * view.scale, viewport.width, margin),
    nudge(top, frame.h * view.scale, viewport.height, margin),
  );
}

export type Pinch = { center: Point; distance: number };

/* two fingers: scale by the spread, pan by the midpoint */
export function pinchView(view: View, from: Pinch, to: Pinch): View {
  if (from.distance <= 0 || to.distance <= 0) {
    return view;
  }

  const zoomed = zoomAbout(view, view.scale * (to.distance / from.distance), from.center);

  return panBy(zoomed, to.center.x - from.center.x, to.center.y - from.center.y);
}
