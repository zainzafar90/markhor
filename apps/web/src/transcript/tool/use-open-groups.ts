import { useCallback, useState } from "react";

import type { GroupSlot } from "./tool-groups.ts";
import { withBlockRevealed, withGroupClosed, withGroupOpen } from "./tool-group-open.ts";
import { groupOpenedAt, type OpenGroups } from "../view/transcript-rows.ts";
import type { TranscriptStore } from "../store/transcript-store.ts";

const NONE: OpenGroups = new Map();

type Owned = { store: TranscriptStore; open: OpenGroups };

export type OpenGroupsControl = {
  open: OpenGroups;
  toggle(headId: string): void;
  reveal(blockId: string): void;
};

/* fold state belongs to one chat, like Zeron */
export function useOpenGroups(
  store: TranscriptStore,
  slots: ReadonlyMap<string, GroupSlot>,
): OpenGroupsControl {
  const [owned, setOwned] = useState<Owned>({ store, open: NONE });

  if (owned.store !== store) {
    setOwned({ store, open: NONE });
  }

  const update = useCallback(
    (change: (open: OpenGroups, isLoaded: (id: string) => boolean) => OpenGroups) => {
      const isLoaded = (id: string): boolean => store.blocks.get(id) !== undefined;

      setOwned((previous) => {
        const current = previous.store === store ? previous.open : NONE;
        const next = change(current, isLoaded);

        return next === current && previous.store === store ? previous : { store, open: next };
      });
    },
    [store],
  );

  const toggle = useCallback(
    (headId: string) => {
      update((open, isLoaded) => {
        const slot = slots.get(headId);
        const members = slot?.kind === "head" ? slot.members : [headId];

        if (groupOpenedAt(members, open) !== null) {
          return withGroupClosed(open, slots, headId);
        }

        return withGroupOpen(open, slots, headId, performance.now(), isLoaded);
      });
    },
    [slots, update],
  );

  const reveal = useCallback(
    (blockId: string) => {
      update((open, isLoaded) =>
        withBlockRevealed(open, slots, blockId, performance.now(), isLoaded),
      );
    },
    [slots, update],
  );

  return { open: owned.store === store ? owned.open : NONE, toggle, reveal };
}
