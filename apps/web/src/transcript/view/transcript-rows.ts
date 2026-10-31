import type { GroupSlot } from "../tool/tool-groups.ts";
import { NO_SPANS, type RewoundSpan, type RewoundSpans } from "../fold/transcript-rewound.ts";

export type HeadSlot = Extract<GroupSlot, { kind: "head" }>;

/* the block a row shows by itself; groups and folds show several */
export function ownBlockId(row: TranscriptRow | undefined): string | null {
  if (row?.kind === "block" || row?.kind === "member" || row?.kind === "folded") {
    return row.blockId;
  }

  return null;
}

/* the first block a row stands for */
export function firstBlockId(row: TranscriptRow): string {
  switch (row.kind) {
    case "group": {
      return row.headId;
    }
    case "rewound": {
      return row.span.ids[0] ?? row.key;
    }
    default: {
      return row.blockId;
    }
  }
}

/* any member id opens its group; value: opened at */
export type OpenGroups = ReadonlyMap<string, number>;

export type TranscriptRow =
  | { kind: "block"; key: string; blockId: string }
  | { kind: "group"; key: string; headId: string; slot: HeadSlot; open: boolean }
  | { kind: "member"; key: string; blockId: string; index: number; openedAt: number }
  /* one row for a rewind's folded blocks */
  | { kind: "rewound"; key: string; span: RewoundSpan; open: boolean }
  /* a folded block read again, after Show */
  | { kind: "folded"; key: string; blockId: string };

/* which rewinds fold, and which of those the reader opened */
export type RewoundFold = { spans: RewoundSpans; shown: ReadonlySet<string> };

const NO_FOLD: RewoundFold = { spans: NO_SPANS, shown: new Set() };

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
  rewound: RewoundFold = NO_FOLD,
): TranscriptRow[] {
  const rows: TranscriptRow[] = [];

  for (const blockId of order) {
    const span = rewound.spans.get(blockId);

    if (span !== undefined) {
      pushFolded(rows, span, blockId, rewound.shown.has(span.key));
      continue;
    }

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

/* the span's first block makes its row; the rest wait for Show */
function pushFolded(
  rows: TranscriptRow[],
  span: RewoundSpan,
  blockId: string,
  open: boolean,
): void {
  if (blockId === span.ids[0]) {
    rows.push({ kind: "rewound", key: span.key, span, open });
  }

  if (open) {
    rows.push({ kind: "folded", key: blockId, blockId });
  }
}

/* only first rows stagger, just after opening */
const STAGGER_ROWS = 8;

const STAGGER_WINDOW_MS = 400;

export function staggers(index: number, openedAt: number, now: number): boolean {
  return index < STAGGER_ROWS && now - openedAt < STAGGER_WINDOW_MS;
}

/* a block's own row, else the group folding it */
export function rowIndexOf(rows: readonly TranscriptRow[], blockId: string): number {
  const own = rows.findIndex((row) => ownBlockId(row) === blockId);

  if (own >= 0) {
    return own;
  }

  const folded = rows.findIndex((row) => row.kind === "rewound" && row.span.ids.includes(blockId));

  if (folded >= 0) {
    return folded;
  }

  return rows.findIndex((row) => row.kind === "group" && row.slot.members.includes(blockId));
}
