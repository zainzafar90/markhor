export type Rect = { left: number; top: number; width: number; height: number };

export type Size = { width: number; height: number };

export type Align = "start" | "center" | "end";

export type Side = "below" | "above";

export type Placement = { left: number; top: number; side: Side };

export type PlaceOptions = { align: Align; gap?: number; margin?: number; prefer?: Side };

function clamp(value: number, low: number, high: number): number {
  return Math.max(low, Math.min(value, Math.max(low, high)));
}

function leftFor(anchor: Rect, size: Size, align: Align): number {
  if (align === "start") {
    return anchor.left;
  }

  if (align === "end") {
    return anchor.left + anchor.width - size.width;
  }

  return anchor.left + (anchor.width - size.width) / 2;
}

/* flips to the side that fits; clamps inside */
export function placeNear(
  anchor: Rect,
  size: Size,
  viewport: Size,
  options: PlaceOptions,
): Placement {
  const gap = options.gap ?? 4;
  const margin = options.margin ?? 8;
  const below = anchor.top + anchor.height + gap;
  const above = anchor.top - gap - size.height;
  const fitsBelow = below + size.height <= viewport.height - margin;
  const fitsAbove = above >= margin;
  const useAbove = options.prefer === "above" ? fitsAbove || !fitsBelow : !fitsBelow && fitsAbove;

  return {
    left: clamp(leftFor(anchor, size, options.align), margin, viewport.width - size.width - margin),
    top: useAbove ? Math.max(margin, above) : below,
    side: useAbove ? "above" : "below",
  };
}

export function rectOf(element: Element): Rect {
  const { left, top, width, height } = element.getBoundingClientRect();

  return { left, top, width, height };
}

/* null is the window: resize or page scroll */
export function scrollMovesAnchor<T>(
  scrolled: { contains(other: T): boolean } | null,
  anchor: T,
): boolean {
  return scrolled === null || scrolled.contains(anchor);
}

function overlaps(anchor: Rect, bounds: Rect): boolean {
  return (
    anchor.top + anchor.height > bounds.top &&
    anchor.top < bounds.top + bounds.height &&
    anchor.left + anchor.width > bounds.left &&
    anchor.left < bounds.left + bounds.width
  );
}

/* clip: the scroll container the anchor sits in */
export function isOnScreen(anchor: Rect, viewport: Size, clip: Rect | null = null): boolean {
  const inViewport = overlaps(anchor, { left: 0, top: 0, ...viewport });

  return inViewport && (clip === null || overlaps(anchor, clip));
}

/* the visual viewport shrinks for the phone keyboard */
export function viewportSize(): Size {
  const visual = window.visualViewport;

  return { width: window.innerWidth, height: visual?.height ?? window.innerHeight };
}

/* measures, then writes once: no layout thrash */
export function placeElement(
  floating: HTMLElement,
  anchor: Element,
  options: PlaceOptions,
): Placement {
  const size = { width: floating.offsetWidth, height: floating.offsetHeight };
  const placed = placeNear(rectOf(anchor), size, viewportSize(), options);

  floating.style.left = `${placed.left}px`;
  floating.style.top = `${placed.top}px`;
  floating.dataset.side = placed.side;
  return placed;
}
