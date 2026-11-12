import { createMatchQueue, startMatchWorker } from "./find-match-queue.ts";
import type { Virtualizer } from "@tanstack/react-virtual";
import { useEffect, type RefObject } from "react";

import { blockAtOrdinal } from "../transcript/store/transcript-ordinal.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { centreOffset, clearMatches, paintMatches, type RowCache } from "./find-paint.ts";
import type { FindStore } from "./find-types.ts";
import { createFindCentering } from "./find-centering.ts";
import { revealNestedMatch } from "./find-nested-scroll.ts";

const WATCHED: MutationObserverInit = { childList: true, subtree: true, characterData: true };

type Painted = {
  find: FindStore;
  store: TranscriptStore;
  viewport: HTMLDivElement;
  canvas: Element;
  virtualizer: Virtualizer<HTMLDivElement, Element>;
};

/* one paint per frame, after the DOM settles */
function watchFind({ find, store, viewport, canvas, virtualizer }: Painted): () => void {
  let frame = 0;
  const centring = createFindCentering();
  let watching = false;
  let stepToken: number | null = null;
  let nestedToken: number | null = null;
  let cache: RowCache = new WeakMap();
  let worker: Worker | null = null;
  let windowed = false;
  const matches = createMatchQueue((request) => {
    if (worker === null) {
      worker = startMatchWorker((reply) => {
        matches.receive(reply);
        schedule();
      });
    }

    worker.postMessage(request, []);
  });

  const observer = new MutationObserver((records) => {
    let relevant = false;

    for (const record of records) {
      const node = record.target instanceof Element ? record.target : record.target.parentElement;
      const row = node?.closest(".transcript-row");

      /* clocks and labels change outside searchable text */
      if (record.type === "childList" || node?.closest("[data-find-text]")) {
        relevant = true;

        if (row) {
          cache.delete(row);
        }
      }
    }

    if (relevant) {
      schedule();
    }
  });

  function paint(): void {
    frame = 0;

    const view = find.view();
    const target = find.target();
    const current = view.current;
    const blockId = current === null ? null : blockAtOrdinal(store.blocks, current.ordinal);
    const painted = paintMatches(
      canvas,
      view.open ? find.pattern() : null,
      blockId === null || current === null ? null : { blockId, k: current.k },
      cache,
      matches.request,
    );
    const { current: range } = painted;

    windowed = painted.windowed;

    if (range === null || target === null) {
      return;
    }

    if (nestedToken !== target.token) {
      nestedToken = target.token;
      revealNestedMatch(range, viewport);
    }

    const delta = centring.offset(target.token, centreOffset(range, viewport));

    if (delta === null) {
      return;
    }

    virtualizer.scrollToOffset(viewport.scrollTop + delta);
    /* mount new rows now, not next frame */
    viewport.dispatchEvent(new Event("scroll"));
    schedule();
  }

  function schedule(): void {
    if (frame === 0) {
      frame = requestAnimationFrame(paint);
    }
  }

  function sync(): void {
    const target = find.target();
    const { open } = find.view();

    const token = open ? (target?.token ?? null) : null;
    const stepped = token !== null && token !== stepToken;

    stepToken = token;
    centring.sync(token);

    if (open !== watching) {
      watching = open;

      if (open) {
        /* closed find saw no mutations; cache is stale */
        cache = new WeakMap();
        observer.observe(canvas, WATCHED);
      } else {
        observer.disconnect();
      }
    }

    if (stepped) {
      /* step paints in the key's own frame */
      cancelAnimationFrame(frame);
      paint();
      return;
    }

    schedule();
  }

  const stop = find.subscribe(sync);

  const onScroll = (): void => {
    if (windowed) {
      schedule();
    }
  };

  viewport.addEventListener("scroll", onScroll, { capture: true, passive: true });
  sync();

  return () => {
    stop();
    worker?.terminate();
    viewport.removeEventListener("scroll", onScroll, true);
    observer.disconnect();
    cancelAnimationFrame(frame);
    clearMatches();
  };
}

/* repaints on DOM change; centres the stepped-to match */
export function useFindPaint(
  find: FindStore | null,
  store: TranscriptStore,
  viewport: RefObject<HTMLDivElement | null>,
  virtualizer: Virtualizer<HTMLDivElement, Element>,
): void {
  useEffect(() => {
    const element = viewport.current;
    const canvas = element?.querySelector(".transcript-canvas");

    if (!find || !element || !canvas) {
      return;
    }

    return watchFind({ find, store, viewport: element, canvas, virtualizer });
  }, [find, store, viewport, virtualizer]);
}
