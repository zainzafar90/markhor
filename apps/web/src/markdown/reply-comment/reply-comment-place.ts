export type Box = { left: number; top: number; right: number; bottom: number };
export type Size = { width: number; height: number };

const EDGE_PX = 8;

/* below the last line; above when the bottom is tight */
export function placePopover(
  anchor: Box,
  size: Size,
  view: Size,
  gap: number,
): { left: number; top: number } {
  const centred = (anchor.left + anchor.right) / 2 - size.width / 2;
  const right = view.width - size.width - EDGE_PX;
  const left = Math.max(EDGE_PX, Math.min(centred, right));
  const below = anchor.bottom + gap;
  const fits = below + size.height <= view.height - EDGE_PX;
  const top = fits ? below : Math.max(EDGE_PX, anchor.top - gap - size.height);

  return { left, top };
}

/* a selection scrolled out of view gets no button */
export function isOnScreen(box: Box, view: Size): boolean {
  return box.bottom > 0 && box.top < view.height && box.right > 0 && box.left < view.width;
}
