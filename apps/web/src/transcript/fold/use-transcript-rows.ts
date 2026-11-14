import { useCallback, useMemo } from "react";

import type { GroupSlot } from "../tool/tool-groups.ts";
import type { OpenGroupsControl } from "../tool/use-open-groups.ts";
import type { TranscriptStore } from "../store/transcript-store.ts";
import { transcriptRows, type RewoundFold, type TranscriptRow } from "../view/transcript-rows.ts";
import { isCardBlock } from "../../agent-show/card-block.ts";
import { parkedStepOf } from "../step/parked-step.ts";
import { groupSlots } from "../tool/tool-groups.ts";
import { foldTurns, groupPartition, isFailedTool, type TurnFolds } from "./turn-fold.ts";
import { useWorkMode } from "./turn-fold-setting.ts";
import { useOpenTurns } from "./use-open-turns.ts";

type TranscriptRows = {
  rows: TranscriptRow[];
  reveal(blockId: string): void;
  toggleTurn(runId: string): void;
};

/* groups need folds first */
export function useTurnFolds(
  store: TranscriptStore,
  order: readonly string[],
  rewound: RewoundFold,
): TurnFolds {
  const mode = useWorkMode();

  return useMemo(
    () => foldTurns(order, store.blocks, mode, (id) => rewound.spans.has(id)),
    [order, store, mode, rewound.spans],
  );
}

/* plans and failures stand alone */
export function useGroupSlots(
  store: TranscriptStore,
  order: readonly string[],
  turns: TurnFolds,
): ReadonlyMap<string, GroupSlot> {
  return useMemo(
    () =>
      groupSlots(
        order,
        (id) => isCardBlock(store.blocks.get(id)) || isFailedTool(store.blocks.get(id)),
        (id) => groupPartition(id, store.blocks.get(id), turns),
        (id) => parkedStepOf(store.blocks.get(id)) !== null,
      ),
    [order, store, turns],
  );
}

/* groups, rewinds and finished turns folded into rows */
export function useTranscriptRows(
  store: TranscriptStore,
  order: readonly string[],
  slots: ReadonlyMap<string, GroupSlot>,
  groups: OpenGroupsControl,
  rewound: RewoundFold,
  turns: TurnFolds,
): TranscriptRows {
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
