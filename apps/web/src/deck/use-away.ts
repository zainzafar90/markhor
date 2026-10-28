import { useEffect, useRef } from "react";

import { readAppMode } from "../app/app-mode.ts";
import type { ChatRow } from "../conversations/sidebar-chat-rows.ts";
import { useLatest } from "../ui/use-latest.ts";
import { changedChats, noteReturns } from "./away-changes.ts";
import { comeBack, hide, startClock, type AwayClock } from "./away-clock.ts";
import { showAway } from "./away-store.ts";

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
): boolean {
  const entries = changedChats(rows, since, backAt);

  if (entries.length === 0) {
    return false;
  }

  showAway(since, now, entries);

  return true;
}

/* watches input and visibility; shown false leaves the page alone */
export function useAwayWatch(rows: readonly ChatRow[], shown: boolean): void {
  const latest = useLatest(rows);
  const backAt = useRef(new Map<string, number>());
  const shelved = useRef<ReadonlySet<string>>(new Set());
  const faked = useRef(false);

  useEffect(() => {
    shelved.current = noteReturns(shelved.current, rows, Date.now(), backAt.current);
  }, [rows]);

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

    let clock: AwayClock = startClock(Date.now());

    function end(): void {
      const now = Date.now();
      const back = comeBack(clock, now);

      clock = back.clock;

      if (back.since !== null) {
        wake(latest.current, backAt.current, back.since, now);
      }
    }

    function onVisibility(): void {
      if (document.visibilityState === "hidden") {
        clock = hide(clock, Date.now());
        return;
      }

      end();
    }

    INPUT_EVENTS.forEach((name) => window.addEventListener(name, end, { passive: true }));
    document.addEventListener("visibilitychange", onVisibility);

    return () => {
      INPUT_EVENTS.forEach((name) => window.removeEventListener(name, end));
      document.removeEventListener("visibilitychange", onVisibility);
    };
  }, [shown, latest]);
}
