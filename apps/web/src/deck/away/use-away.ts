import { useEffect, useRef } from "react";

import { readAppMode } from "../../app/app-mode.ts";
import { useEnvironments } from "../../environments/environments-context.tsx";
import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { useLatest } from "../../ui/use-latest.ts";
import { changedChats, noteReturns } from "./away-changes.ts";
import { comeBack, hide, startClock, type AwayClock } from "./away-clock.ts";
import { reconcileAway } from "./away-store.ts";
import { createAwayBoundaryReader } from "./away-boundary-reader.ts";

const INPUT_EVENTS = ["pointerdown", "pointermove", "keydown", "wheel"] as const;

/* ?away=134 fakes a break of that many minutes; mock mode only */
function fakeAwayMinutes(): number | null {
  if (readAppMode(window.location.search).kind !== "mock") {
    return null;
  }

  const minutes = Number(new URLSearchParams(window.location.search).get("away"));

  return Number.isFinite(minutes) && minutes > 0 ? minutes : null;
}

/* nothing changed: no box */
function wake(
  rows: readonly ChatRow[],
  backAt: Map<string, number>,
  since: number,
  now: number,
  before: readonly ChatRow[] = [],
  ordinals: ReadonlyMap<string, number> = new Map(),
): boolean {
  const entries = changedChats(rows, since, backAt, now, before).map((entry) => ({
    ...entry,
    fromOrdinal: ordinals.get(entry.key),
  }));

  if (entries.length === 0) {
    return false;
  }

  reconcileAway(since, now, entries);

  return true;
}

/* watches input and visibility; shown false leaves the page alone */
export function useAwayWatch(rows: readonly ChatRow[], shown: boolean): void {
  const latest = useLatest(rows);
  const sessions = useEnvironments().sessions;
  const boundaries = useRef(createAwayBoundaryReader());
  const backAt = useRef(new Map<string, number>());
  const shelved = useRef<ReadonlySet<string>>(new Set());
  const faked = useRef(false);
  const clock = useRef<AwayClock | null>(null);
  const activeRows = useRef(rows);
  const breakRows = useRef(rows);
  const activeOrdinals = useRef<ReadonlyMap<string, number>>(new Map());
  const breakOrdinals = useRef<ReadonlyMap<string, number>>(new Map());

  useEffect(() => {
    boundaries.current.refresh(shown ? sessions : []);
  });

  useEffect(() => {
    shelved.current = noteReturns(shelved.current, rows, Date.now(), backAt.current);

    const interval = clock.current?.interval;

    if (shown && interval !== null && interval !== undefined) {
      wake(
        rows,
        backAt.current,
        interval.since,
        interval.until,
        breakRows.current,
        breakOrdinals.current,
      );
    }
  }, [rows, shown]);

  useEffect(() => {
    const minutes = fakeAwayMinutes();

    if (!shown || minutes === null || faked.current || rows.length === 0) {
      return;
    }

    const now = Date.now();

    faked.current = wake(rows, backAt.current, now - minutes * 60_000, now);
  }, [shown, rows]);

  useEffect(() => {
    if (!shown) {
      return;
    }

    const reader = boundaries.current;

    clock.current = startClock(Date.now());
    activeRows.current = latest.current;
    activeOrdinals.current = reader.read();

    function end(): void {
      if (clock.current === null || document.visibilityState === "hidden") {
        return;
      }

      const now = Date.now();
      const back = comeBack(clock.current, now);

      clock.current = back.clock;

      if (back.since !== null) {
        breakRows.current = activeRows.current;
        breakOrdinals.current = activeOrdinals.current;
        wake(
          latest.current,
          backAt.current,
          back.since,
          now,
          breakRows.current,
          breakOrdinals.current,
        );
      }

      activeRows.current = latest.current;
      activeOrdinals.current = reader.read();
    }

    function onVisibility(): void {
      if (document.visibilityState === "hidden" && clock.current !== null) {
        clock.current = hide(clock.current, Date.now());
        return;
      }

      end();
    }

    INPUT_EVENTS.forEach((name) => window.addEventListener(name, end, { passive: true }));
    document.addEventListener("visibilitychange", onVisibility);

    return () => {
      INPUT_EVENTS.forEach((name) => window.removeEventListener(name, end));
      document.removeEventListener("visibilitychange", onVisibility);
      clock.current = null;
      reader.dispose();
    };
  }, [shown, latest]);
}
