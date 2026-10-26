export type View = { scale: number; x: number; y: number };

export type Size = { w: number; h: number };

export type Point = { x: number; y: number };

export const MIN_SCALE = 0.1;

export const MAX_SCALE = 8;

export function clampScale(scale: number): number {
  return Math.min(MAX_SCALE, Math.max(MIN_SCALE, scale));
}

/* the whole picture in the box, centred, never magnified */
export function fitView(content: Size, box: Size): View {
  const scale = Math.min(1, box.w / content.w, box.h / content.h);

  return {
    scale,
    x: (box.w - content.w * scale) / 2,
    y: (box.h - content.h * scale) / 2,
  };
}

/* the picture point under `at` stays under it */
export function zoomAt(view: View, factor: number, at: Point): View {
  const scale = clampScale(view.scale * factor);
  const ratio = scale / view.scale;

  return { scale, x: at.x - (at.x - view.x) * ratio, y: at.y - (at.y - view.y) * ratio };
}

export function pinchRatio(startGap: number, gap: number): number {
  return startGap > 0 ? gap / startGap : 1;
}
