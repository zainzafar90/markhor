export type Size = { width: number; height: number };

const WIDE_MARGIN = 32;
const PHONE_MARGIN = 16;
const PHONE_MAX_WIDTH = 600;
const CAPTION_HEIGHT = 28;
const NAV_HEIGHT = 56;
/* under half size is hard to read */
const EXPAND_BELOW = 0.5;
const SWIPE_MIN_PX = 48;

export function marginFor(viewportWidth: number): number {
  return viewportWidth <= PHONE_MAX_WIDTH ? PHONE_MARGIN : WIDE_MARGIN;
}

/* room for the image: margins, caption, arrows */
export function stageBox(viewport: Size, gallery: boolean): Size {
  const margin = marginFor(viewport.width);
  const reserved = CAPTION_HEIGHT + (gallery ? NAV_HEIGHT : 0);

  return {
    width: Math.max(1, viewport.width - 2 * margin),
    height: Math.max(1, viewport.height - 2 * margin - reserved),
  };
}

/* never larger than natural size */
export function fitScale(natural: Size, box: Size): number {
  return Math.min(1, box.width / natural.width, box.height / natural.height);
}

function scaled(natural: Size, scale: number): Size {
  return { width: Math.round(natural.width * scale), height: Math.round(natural.height * scale) };
}

export function fitSize(natural: Size, box: Size): Size {
  return scaled(natural, fitScale(natural, box));
}

export function actualWidthSize(natural: Size, box: Size): Size {
  return scaled(natural, Math.min(1, box.width / natural.width));
}

export function canExpand(natural: Size, box: Size): boolean {
  return fitScale(natural, box) < EXPAND_BELOW;
}

/* clamped: no wrap at the ends */
export function stepIndex(index: number, count: number, by: 1 | -1): number {
  return Math.min(Math.max(index + by, 0), count - 1);
}

export function positionLabel(index: number, count: number): string {
  return `${index + 1} / ${count}`;
}

/* a mostly horizontal drag moves one image */
export function swipeStep(dx: number, dy: number): 1 | -1 | 0 {
  if (Math.abs(dx) < SWIPE_MIN_PX || Math.abs(dx) < 1.5 * Math.abs(dy)) {
    return 0;
  }

  return dx < 0 ? 1 : -1;
}
