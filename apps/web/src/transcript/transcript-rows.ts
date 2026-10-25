import type { GroupSlot } from "./tool-groups.ts";

export type HeadSlot = Extract<GroupSlot, { kind: "head" }>;

/* any member id opens its group; value: opened at */
export type OpenGroups = ReadonlyMap<string, number>;

export type TranscriptRow =
  | { kind: "block"; key: string; blockId: string }
  | { kind: "group"; key: string; headId: string; slot: HeadSlot; open: boolean }
  | { kind: "member"; key: string; blockId: string; index: number; openedAt: number };

export function groupOpenedAt(members: readonly string[], open: OpenGroups): number | null {
  for (const id of members) {
    const at = open.get(id);

    if (at !== undefined) {
      return at;
    }
  }

  return null;
}

/* closed members never reach the virtualizer */
export function transcriptRows(
  order: readonly string[],
  slots: ReadonlyMap<string, GroupSlot>,
  open: OpenGroups,
): TranscriptRow[] {
  const rows: TranscriptRow[] = [];

  for (const blockId of order) {
    const slot = slots.get(blockId);

    if (slot?.kind === "member") {
      continue;
    }

    if (slot?.kind !== "head") {
      rows.push({ kind: "block", key: blockId, blockId });
      continue;
    }

    const openedAt = groupOpenedAt(slot.members, open);

    rows.push({
      kind: "group",
      key: `fold:${blockId}`,
      headId: blockId,
      slot,
      open: openedAt !== null,
    });

    if (openedAt !== null) {
      slot.members.forEach((id, index) => {
        rows.push({ kind: "member", key: id, blockId: id, index, openedAt });
      });
    }
  }

  return rows;
}

/* only first rows stagger, just after opening */
const STAGGER_ROWS = 8;

const STAGGER_WINDOW_MS = 400;

export function staggers(index: number, openedAt: number, now: number): boolean {
  return index < STAGGER_ROWS && now - openedAt < STAGGER_WINDOW_MS;
}

/* a block's own row, else the group folding it */
export function rowIndexOf(rows: readonly TranscriptRow[], blockId: string): number {
  const own = rows.findIndex((row) => row.kind !== "group" && row.blockId === blockId);

  if (own >= 0) {
    return own;
  }

  return rows.findIndex((row) => row.kind === "group" && row.slot.members.includes(blockId));
}
