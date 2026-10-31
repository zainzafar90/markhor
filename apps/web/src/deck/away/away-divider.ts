import type { BlockIndex } from "../../transcript/store/transcript-blocks.ts";
import {
  firstBlockId,
  rowIndexOf,
  type TranscriptRow,
} from "../../transcript/view/transcript-rows.ts";
import type { TranscriptStore } from "../../transcript/store/transcript-store.ts";

type BoundarySource = {
  environment: { key: string };
  sync: {
    warmIds(): readonly string[];
    peek(id: string): Pick<TranscriptStore, "blocks" | "phase" | "activeRunId"> | undefined;
  };
};

export function captureOrdinal(store: Pick<TranscriptStore, "blocks" | "activeRunId">): number {
  const runId = store.activeRunId();

  if (runId === null) {
    return store.blocks.nextOrdinal();
  }

  /* streaming blocks keep their ordinal */
  const id = store.blocks.order().findLast((key) => {
    const block = store.blocks.get(key);

    return block?.run_id === runId && block.rewound === undefined;
  });

  return store.blocks.get(id ?? "")?.ordinal ?? store.blocks.nextOrdinal();
}

export function captureAwayOrdinals(
  sessions: readonly BoundarySource[],
): ReadonlyMap<string, number> {
  const ordinals = new Map<string, number>();

  for (const session of sessions) {
    for (const id of session.sync.warmIds()) {
      const store = session.sync.peek(id);
      const phase = store?.phase();

      if (store === undefined || phase?.kind !== "ready" || phase.window !== "latest") {
        continue;
      }

      ordinals.set(`${session.environment.key}:${id}`, captureOrdinal(store));
    }
  }

  return ordinals;
}

export function awayDividerKey(
  rows: readonly TranscriptRow[],
  blocks: BlockIndex,
  fromOrdinal: number,
): string | null {
  const blockId = blocks.order().find((id) => {
    const block = blocks.get(id);

    return block !== undefined && block.rewound === undefined && block.ordinal >= fromOrdinal;
  });

  if (blockId === undefined) {
    return null;
  }

  const index = rowIndexOf(rows, blockId);
  const row = rows[index];

  if (row === undefined || blocks.get(firstBlockId(row))?.rewound !== undefined) {
    return null;
  }

  return row.key;
}

export function awayPromptOrdinal(
  blocks: BlockIndex,
  since: number,
  changed = false,
): number | null {
  let previous: number | null = null;

  for (const id of blocks.order()) {
    const block = blocks.get(id);

    if (
      block?.kind !== "user_text" ||
      block.rewound !== undefined ||
      block.sent_at === undefined ||
      block.status === "queued"
    ) {
      continue;
    }

    const sentAt = Date.parse(block.sent_at);

    if (sentAt >= since) {
      return block.ordinal;
    }

    if (sentAt < since) {
      previous = Math.max(previous ?? 0, block.ordinal);
    }
  }

  return changed ? previous : null;
}
