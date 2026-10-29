import { useMemo, useSyncExternalStore } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { TimelineTurns } from "../contract/timeline-contract.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { loadedTimeline } from "./timeline-loaded.ts";

const NO_BLOCKS: readonly string[] = [];

const NEVER = (): (() => void) => () => undefined;

/* subscribes only while on: a stream's new blocks must not render the strip */
export function useLoadedTimeline(
  store: TranscriptStore,
  slots: number,
  on: boolean,
): TimelineTurns | null {
  const session = useAppSession();
  const order = useSyncExternalStore(
    on ? store.blocks.subscribeOrder : NEVER,
    on ? store.blocks.order : () => NO_BLOCKS,
  );

  return useMemo(
    () =>
      on
        ? loadedTimeline(
            order.flatMap((id) => store.blocks.get(id) ?? []),
            slots,
            session.sync.snapshot().environment?.environment_id ?? "",
          )
        : null,
    [on, order, slots, store, session],
  );
}
