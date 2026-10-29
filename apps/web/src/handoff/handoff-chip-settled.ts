import { useSyncExternalStore } from "react";

import type { Block } from "../contract/block-contract.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import type { ChipView } from "./handoff-chip-view.ts";

/* the switch is on the transcript when it is the newest block */
export function endsWithSwitch(
  order: readonly string[],
  get: (blockId: string) => Block | undefined,
): boolean {
  const newest = order.at(-1);

  return newest !== undefined && get(newest)?.kind === "agent_switch";
}

export function useSwitchDivider(store: TranscriptStore): boolean {
  return useSyncExternalStore(store.blocks.subscribeAny, () =>
    endsWithSwitch(store.blocks.order(), store.blocks.get),
  );
}

/* a note the divider already says goes; a problem stays */
export function settledChip(view: ChipView | null, dividerShown: boolean): ChipView | null {
  if (view === null || !dividerShown) {
    return view;
  }

  return view.kind === "refused" || view.kind === "failed" ? view : null;
}
