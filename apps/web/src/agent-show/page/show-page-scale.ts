/* logical size; scaled down in CSS */
export const STILL_WIDTH = 1280;
export const STILL_HEIGHT = 800;

export function stillScale(boxWidth: number): number | null {
  return boxWidth > 0 ? boxWidth / STILL_WIDTH : null;
}
