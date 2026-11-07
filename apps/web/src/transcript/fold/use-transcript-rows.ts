import { useCallback, useMemo } from "react";

import type { GroupSlot } from "../tool/tool-groups.ts";
import type { OpenGroupsControl } from "../tool/use-open-groups.ts";
import type { TranscriptStore } from "../store/transcript-store.ts";
import { transcriptRows, type RewoundFold, type TranscriptRow } from "../view/transcript-rows.ts";
import { foldTurns } from "./turn-fold.ts";
import { useWorkMode } from "./turn-fold-setting.ts";
import { useOpenTurns } from "./use-open-turns.ts";

export type TranscriptRows = {
  rows: TranscriptRow[];
  reveal(blockId: string): void;
  toggleTurn(runId: string): void;
};

/* groups, rewinds and finished turns folded into rows */
export function useTranscriptRows(
  store: TranscriptStore,
  order: readonly string[],
  slots: ReadonlyMap<string, GroupSlot>,
  groups: OpenGroupsControl,
  rewound: RewoundFold,
): TranscriptRows {
  const mode = useWorkMode();
  const turns = useMemo(
    () => foldTurns(order, store.blocks, mode, (id) => rewound.spans.has(id)),
    [order, store, mode, rewound.spans],
  );
  const openTurns = useOpenTurns(store.conversationId, turns);
  const rows = useMemo(
    () => transcriptRows(order, slots, groups.open, rewound, turns, openTurns.open),
    [order, slots, groups.open, rewound, turns, openTurns.open],
  );
  const { reveal: revealGroup } = groups;
  const { reveal: revealTurn, toggle: toggleTurn } = openTurns;
  const reveal = useCallback(
    (blockId: string) => {
      revealGroup(blockId);
      revealTurn(blockId);
    },
    [revealGroup, revealTurn],
  );

  return { rows, reveal, toggleTurn };
}
