import { visibleTextWindow, visibleWindow } from "./find-visible-window.ts";

type Segment = { start: number; end: number };

type Rectangle = { top: number; bottom: number; left: number; right: number };

export function segmentWindows(
  segments: readonly Segment[],
  rectAt: (at: number) => Rectangle,
  view: Rectangle,
): Segment[] {
  const visibleSegments = visibleWindow(
    segments.length,
    (at) => {
      const segment = segments[at];

      if (segment === undefined) {
        return { top: Infinity, bottom: Infinity };
      }

      return {
        top: rectAt(segment.start).top,
        bottom: rectAt(Math.max(segment.start, segment.end - 1)).bottom,
      };
    },
    view,
  );

  return segments
    .slice(visibleSegments.start, visibleSegments.end)
    .map((segment) => {
      const visible = visibleTextWindow(
        segment.end - segment.start,
        (at) => rectAt(segment.start + at),
        view,
      );

      return { start: segment.start + visible.start, end: segment.start + visible.end };
    })
    .filter((window) => window.start < window.end);
}
