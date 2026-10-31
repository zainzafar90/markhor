import type { GroupSlot } from "./tool-groups.ts";
import { groupOpenedAt, type OpenGroups } from "../view/transcript-rows.ts";

function membersOf(slots: ReadonlyMap<string, GroupSlot>, headId: string): readonly string[] {
  const slot = slots.get(headId);

  return slot?.kind === "head" ? slot.members : [headId];
}

export function withGroupOpen(
  open: OpenGroups,
  slots: ReadonlyMap<string, GroupSlot>,
  headId: string,
  now: number,
  isLoaded: (blockId: string) => boolean,
): OpenGroups {
  const next = new Map([...open].filter(([id]) => isLoaded(id)));

  next.set(membersOf(slots, headId)[0] ?? headId, now);
  return next;
}

export function withGroupClosed(
  open: OpenGroups,
  slots: ReadonlyMap<string, GroupSlot>,
  headId: string,
): OpenGroups {
  const next = new Map(open);

  membersOf(slots, headId).forEach((id) => next.delete(id));
  return next;
}

function headOf(slots: ReadonlyMap<string, GroupSlot>, blockId: string): string | null {
  const slot = slots.get(blockId);

  if (slot?.kind === "member") {
    return slot.head;
  }

  return slot?.kind === "head" ? blockId : null;
}

/* same map back when nothing needs opening */
export function withBlockRevealed(
  open: OpenGroups,
  slots: ReadonlyMap<string, GroupSlot>,
  blockId: string,
  now: number,
  isLoaded: (blockId: string) => boolean,
): OpenGroups {
  const head = headOf(slots, blockId);

  if (head === null || groupOpenedAt(membersOf(slots, head), open) !== null) {
    return open;
  }

  return withGroupOpen(open, slots, head, now, isLoaded);
}
