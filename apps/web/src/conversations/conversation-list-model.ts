/* only visible rows mount past this */
export const VIRTUALIZE_AFTER = 150;

export function virtualizeItems(count: number): boolean {
  return count > VIRTUALIZE_AFTER;
}
