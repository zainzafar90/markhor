import { useEffect, useState, type RefObject } from "react";

import { slotsFor } from "./timeline-groups.ts";

/* a resize drag asks once it settles */
const SETTLE_MS = 150;

/* 0 while hidden, so nothing is fetched */
export function useStripSlots(strip: RefObject<HTMLElement | null>): number {
  const [slots, setSlots] = useState(0);

  useEffect(() => {
    const element = strip.current;

    if (!element) {
      return;
    }

    let timer: ReturnType<typeof setTimeout> | undefined;
    let shown = 0;
    const observer = new ResizeObserver(([entry]) => {
      const next = slotsFor(entry?.contentRect.height ?? 0);

      clearTimeout(timer);

      /* first show and hiding apply at once */
      if (shown === 0 || next === 0) {
        shown = next;
        setSlots(next);
        return;
      }

      timer = setTimeout(() => {
        shown = next;
        setSlots(next);
      }, SETTLE_MS);
    });

    observer.observe(element);

    return () => {
      clearTimeout(timer);
      observer.disconnect();
    };
  }, [strip]);

  return slots;
}
