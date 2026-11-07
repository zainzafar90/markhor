import type { Virtualizer } from "@tanstack/react-virtual";
import { useLayoutEffect, useRef, useSyncExternalStore } from "react";

import { blockAtOrdinal } from "../transcript/store/transcript-ordinal.ts";
import { ownBlockId, type TranscriptRow } from "../transcript/view/transcript-rows.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import type { FindStore, FindTarget } from "./find-types.ts";
import { loadFindTarget } from "./find-reveal-load.ts";
import { shouldReveal } from "./find-reveal-once.ts";

type RevealActions = { reveal(blockId: string): void; unstick(): void };

const NONE = (): null => null;
const QUIET = (): (() => void) => () => {};

function isMounted(virtualizer: Virtualizer<HTMLDivElement, Element>, index: number): boolean {
  return virtualizer.getVirtualItems().some((item) => item.index === index);
}

/* loads, unfolds and mounts the stepped-to block */
export function useFindReveal(
  find: FindStore | null,
  store: TranscriptStore,
  rows: readonly TranscriptRow[],
  virtualizer: Virtualizer<HTMLDivElement, Element>,
  actions: RevealActions,
): void {
  const target: FindTarget | null = useSyncExternalStore(
    find?.subscribe ?? QUIET,
    find?.target ?? NONE,
  );
  const loading = useRef<number | null>(null);
  const scrolled = useRef<number | null>(null);
  const revealed = useRef<number | null>(null);
  const { reveal, unstick } = actions;

  useLayoutEffect(() => {
    if (find === null || target === null) {
      return;
    }

    const blockId = blockAtOrdinal(store.blocks, target.ordinal);

    if (blockId === null) {
      if (loading.current !== target.token) {
        loading.current = target.token;
        void loadFindTarget(find, store, target);
      }

      return;
    }

    if (shouldReveal(revealed.current, target.token)) {
      revealed.current = target.token;
      reveal(blockId);
    }

    /* folded members wait for their group to open */
    const index = rows.findIndex((row) => ownBlockId(row) === blockId);

    if (index < 0 || scrolled.current === target.token) {
      return;
    }

    scrolled.current = target.token;
    unstick();

    if (!isMounted(virtualizer, index)) {
      virtualizer.scrollToIndex(index, { align: "center" });
    }
  }, [find, target, rows, store, virtualizer, reveal, unstick]);
}
