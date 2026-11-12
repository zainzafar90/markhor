import { useEffect, useLayoutEffect, useRef, useState, type RefObject } from "react";

import { slotsFor } from "./timeline-groups.ts";

/* a resize drag asks once it settles */
const SETTLE_MS = 150;

/* more slots than turns change no mark */
function sameMarks(shown: number, next: number, fit: number | null): boolean {
  return fit !== null && shown >= fit && next >= fit;
}

/* 0 while hidden, so nothing is fetched */
export function useStripSlots(
  strip: RefObject<HTMLElement | null>,
  fit: RefObject<number | null>,
): number {
  const [slots, setSlots] = useState(0);
  const real = useRef(0);
  const shown = useRef(0);

  /* turns outgrew the slots a skip kept */
  /* oxlint-disable-next-line react-hooks/exhaustive-deps */
  useEffect(() => {
    shown.current = slots;

    if (real.current > 0 && real.current < slots && !sameMarks(slots, real.current, fit.current)) {
      setSlots(real.current);
    }
  });

  useLayoutEffect(() => {
    const element = strip.current;

    if (!element) {
      return;
    }

    /* skip the observer's first-frame wait */
    const initial = slotsFor(element.clientHeight);

    if (initial > 0) {
      real.current = initial;
      shown.current = initial;
      setSlots(initial);
    }

    let timer: ReturnType<typeof setTimeout> | undefined;
    const observer = new ResizeObserver(([entry]) => {
      const next = slotsFor(entry?.contentRect.height ?? 0);

      clearTimeout(timer);
      real.current = next;

      if (next === shown.current) {
        return;
      }

      if (shown.current > 0 && sameMarks(shown.current, next, fit.current)) {
        return;
      }

      /* first show and hiding apply at once */
      if (shown.current === 0 || next === 0) {
        shown.current = next;
        setSlots(next);
        return;
      }

      timer = setTimeout(() => {
        shown.current = next;
        setSlots(next);
      }, SETTLE_MS);
    });

    observer.observe(element);

    return () => {
      clearTimeout(timer);
      observer.disconnect();
    };
  }, [strip, fit]);

  return slots;
}
