import type { Virtualizer } from "@tanstack/react-virtual";
import { useEffect, type RefObject } from "react";

import { blockAtOrdinal } from "../transcript/transcript-ordinal.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { centreOffset, clearMatches, paintMatches, type RowCache } from "./find-paint.ts";
import type { FindStore } from "./find-types.ts";

/* rows can still grow while measured */
const CENTRE_TRIES = 12;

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
  let centring: number | null = null;
  let tries = 0;
  let watching = false;
  const cache: RowCache = new WeakMap();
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
    const range = paintMatches(
      canvas,
      view.open ? find.pattern() : null,
      blockId === null || current === null ? null : { blockId, k: current.k },
      cache,
    );

    if (range === null || target === null || centring !== target.token) {
      return;
    }

    const delta = centreOffset(range, viewport);

    if (delta === null || tries >= CENTRE_TRIES) {
      centring = null;
      return;
    }

    tries += 1;
    virtualizer.scrollToOffset(viewport.scrollTop + delta);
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

    if (open && target !== null && target.token !== centring) {
      centring = target.token;
      tries = 0;
    }

    if (open !== watching) {
      watching = open;

      if (open) {
        observer.observe(canvas, WATCHED);
      } else {
        observer.disconnect();
      }
    }

    schedule();
  }

  const stop = find.subscribe(sync);

  sync();

  return () => {
    stop();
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
