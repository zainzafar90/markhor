import type { Virtualizer } from "@tanstack/react-virtual";
import { useLayoutEffect, useRef, useSyncExternalStore } from "react";

import { blockAtOrdinal } from "../transcript/transcript-ordinal.ts";
import type { TranscriptRow } from "../transcript/transcript-rows.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import type { FindStore, FindTarget } from "./find-types.ts";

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
  const { reveal, unstick } = actions;

  useLayoutEffect(() => {
    if (find === null || target === null) {
      return;
    }

    const blockId = blockAtOrdinal(store.blocks, target.ordinal);

    if (blockId === null) {
      if (loading.current !== target.token) {
        loading.current = target.token;
        void store.loadAround(target.ordinal).then(() => {
          const loaded = store.phase().kind === "ready";

          if (loaded && blockAtOrdinal(store.blocks, target.ordinal) === null) {
            find.drop(target.ordinal);
          }
        });
      }

      return;
    }

    reveal(blockId);

    /* a folded member waits for its group to open */
    const index = rows.findIndex((row) => row.kind !== "group" && row.blockId === blockId);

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
