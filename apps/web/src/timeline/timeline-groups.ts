import type { TurnGroup } from "../contract/conversation/timeline-contract.ts";
import type { MatchList } from "../find/find-matches.ts";

/* B15: one mark per 6 px at most */
const SLOT_PX = 6;

/* the server's cap */
export const MAX_SLOTS = 400;

export function slotsFor(heightPx: number): number {
  return Math.min(MAX_SLOTS, Math.floor(heightPx / SLOT_PX));
}

/* before the first turn is group 0 */
export function groupAt(groups: readonly TurnGroup[], ordinal: number): number {
  let low = 0;
  let high = groups.length - 1;

  while (low < high) {
    const middle = (low + high + 1) >> 1;

    if ((groups[middle]?.ordinal ?? 0) <= ordinal) {
      low = middle;
    } else {
      high = middle - 1;
    }
  }

  return Math.max(0, low);
}

/* null at the ends; no active starts latest */
export function stepGroup(active: number | null, count: number, delta: 1 | -1): number | null {
  const next = (active ?? count - 1) + delta;

  return next >= 0 && next < count ? next : null;
}

export function markLabels(groups: readonly TurnGroup[]): string[] {
  let first = 1;

  return groups.map((group) => {
    const range =
      group.turns > 1 ? `Prompts ${first} to ${first + group.turns - 1}` : `Prompt ${first}`;

    first += group.turns;
    return group.bookmarked ? `${range}, bookmarked` : range;
  });
}

/* groups with at least one find match */
export function hitGroups(groups: readonly TurnGroup[], list: MatchList): ReadonlySet<number> {
  const hits = new Set<number>();

  if (groups.length === 0) {
    return hits;
  }

  for (const ordinal of list.ordinals) {
    hits.add(groupAt(groups, ordinal));
  }

  return hits;
}
