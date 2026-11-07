import type { GroupSlot } from "../tool/tool-groups.ts";
import { NO_SPANS, type RewoundSpan, type RewoundSpans } from "../fold/transcript-rewound.ts";
import { NO_TURN_FOLDS, type TurnFold, type TurnFolds } from "../fold/turn-fold.ts";

export type HeadSlot = Extract<GroupSlot, { kind: "head" }>;

export function ownBlockId(row: TranscriptRow | undefined): string | null {
  return row !== undefined && "blockId" in row ? row.blockId : null;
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
    case "turn": {
      return row.fold.ids[0] ?? row.key;
    }
    default: {
      return row.blockId;
    }
  }
}

/* any member opens its group; value: opened at */
export type OpenGroups = ReadonlyMap<string, number>;

export type TranscriptRow =
  | { kind: "block"; key: string; blockId: string }
  | { kind: "group"; key: string; headId: string; slot: HeadSlot; open: boolean }
  | { kind: "member"; key: string; blockId: string; index: number; openedAt: number }
  /* one row for a rewind's folded blocks */
  | { kind: "rewound"; key: string; span: RewoundSpan; open: boolean }
  /* a folded block read again, after Show */
  | { kind: "folded"; key: string; blockId: string }
  /* a finished turn's work behind one row */
  | { kind: "turn"; key: string; fold: TurnFold; open: boolean }
  /* a folded turn keeps changes only */
  | { kind: "turn_end"; key: string; blockId: string };

/* run ids whose fold is open */
export type OpenTurns = ReadonlySet<string>;

const NO_OPEN_TURNS: OpenTurns = new Set();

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
  turns: TurnFolds = NO_TURN_FOLDS,
  openTurns: OpenTurns = NO_OPEN_TURNS,
): TranscriptRow[] {
  const rows: TranscriptRow[] = [];

  for (const blockId of order) {
    const span = rewound.spans.get(blockId);

    if (span !== undefined) {
      pushFolded(rows, span, blockId, rewound.shown.has(span.key));
      continue;
    }

    if (turns.ends.has(blockId)) {
      rows.push({ kind: "turn_end", key: blockId, blockId });
      continue;
    }

    if (hiddenByTurn(rows, turns, openTurns, blockId)) {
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

/* true while the block turn is closed */
function hiddenByTurn(
  rows: TranscriptRow[],
  turns: TurnFolds,
  openTurns: OpenTurns,
  blockId: string,
): boolean {
  const fold = turns.work.get(blockId);

  if (fold === undefined) {
    return false;
  }

  const open = openTurns.has(fold.runId);

  if (blockId === fold.ids[0]) {
    rows.push({ kind: "turn", key: `turn:${blockId}`, fold, open });
  }

  return !open;
}

/* span's first block makes row; rest await Show */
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

export function rowIndexOf(rows: readonly TranscriptRow[], blockId: string): number {
  const own = rows.findIndex((row) => ownBlockId(row) === blockId);

  if (own >= 0) {
    return own;
  }

  const folded = rows.findIndex((row) => row.kind === "rewound" && row.span.ids.includes(blockId));

  if (folded >= 0) {
    return folded;
  }

  const turn = rows.findIndex((row) => row.kind === "turn" && row.fold.ids.includes(blockId));

  if (turn >= 0) {
    return turn;
  }

  return rows.findIndex((row) => row.kind === "group" && row.slot.members.includes(blockId));
}
