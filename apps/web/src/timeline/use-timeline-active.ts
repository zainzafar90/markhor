import { useEffect, useState, type RefObject } from "react";

import type { TurnGroup } from "../contract/conversation/timeline-contract.ts";
import { topRowOrdinal } from "../transcript/store/transcript-ordinal.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { groupAt } from "./timeline-groups.ts";

/* the group at the viewport top; same value never re-renders */
export function useTimelineActive(
  viewport: RefObject<HTMLDivElement | null>,
  store: TranscriptStore,
  groups: readonly TurnGroup[],
): number | null {
  const [active, setActive] = useState<number | null>(null);

  useEffect(() => {
    const element = viewport.current;

    if (!element || groups.length === 0) {
      return;
    }

    let frame = 0;

    const update = (): void => {
      frame = 0;

      const ordinal = topRowOrdinal(element, store.blocks);

      setActive(ordinal === null ? null : groupAt(groups, ordinal));
    };

    const schedule = (): void => {
      if (frame === 0) {
        frame = requestAnimationFrame(update);
      }
    };

    const stopOrder = store.blocks.subscribeOrder(schedule);

    schedule();
    element.addEventListener("scroll", schedule, { passive: true });

    return () => {
      stopOrder();
      element.removeEventListener("scroll", schedule);
      cancelAnimationFrame(frame);
    };
  }, [viewport, store, groups]);

  return active;
}
