/* past this many lines only the visible ones mount */
export const VIRTUALIZE_AFTER = 150;

export function virtualizeItems(count: number): boolean {
  return count > VIRTUALIZE_AFTER;
}
