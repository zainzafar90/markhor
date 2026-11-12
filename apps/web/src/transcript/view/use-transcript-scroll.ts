import { estimateFor, openingOf } from "./transcript-row-estimate.ts";
import { elementScroll, useVirtualizer, type Virtualizer } from "@tanstack/react-virtual";
import { useCallback, useLayoutEffect, useMemo, useRef, useState, type RefObject } from "react";

import { firstBlockId, rowIndexOf, type TranscriptRow } from "./transcript-rows.ts";
import type { TranscriptStore } from "../store/transcript-store.ts";
import { followLatest } from "./transcript-follow.ts";
import { pinAfterShift } from "./transcript-scroll-shift.ts";
import { observeTranscriptHeights } from "./transcript-resize.ts";
import { useFollowState } from "./use-follow-state.ts";
import { useScrollIntent, type ScrollIntent } from "./use-scroll-intent.ts";
import { useSettledOverscan } from "./use-settled-overscan.ts";
import { useTranscriptFocus } from "./use-transcript-focus.ts";

const LOAD_OLDER_DISTANCE_PX = 800;

type Anchor = { blockId: string; offset: number; firstKey: string | undefined };

export type TranscriptScroll = {
  viewport: RefObject<HTMLDivElement | null>;
  column: RefObject<HTMLDivElement | null>;
  virtualizer: Virtualizer<HTMLDivElement, Element>;
  canvas(node: HTMLElement | null): void;
  focus: string | null;
  intent: ScrollIntent;
  loadOlder(): void;
  toLatest(): void;
  onScroll(): void;
  unstick(): void;
};

const anchorId = firstBlockId;

export function useTranscriptScroll(
  store: TranscriptStore,
  rows: readonly TranscriptRow[],
  reveal: (blockId: string) => void,
): TranscriptScroll {
  const viewport = useRef<HTMLDivElement | null>(null);
  const { state: follow, unstick, press, hold, read, layoutChanged } = useFollowState();
  const anchor = useRef<Anchor | null>(null);
  const column = useRef<HTMLDivElement | null>(null);
  const totalSize = useRef(0);
  /* a command: drops the library's pending clamp retry */
  const pin = useCallback(
    (instance: Virtualizer<HTMLDivElement, Element>) => {
      const element = viewport.current;

      if (element && follow.current.stuck) {
        instance.scrollToEnd();
        follow.current.lastTop = element.scrollTop;
        follow.current.followWrite = element.scrollTop;
      }
    },
    [follow],
  );
  const scrollTo = useMemo(
    () => pinAfterShift(elementScroll, () => follow.current.stuck, pin),
    [follow, pin],
  );
  const settled = useSettledOverscan();
  const [opening] = useState(() => openingOf(rows, window.innerHeight, 84));
  /* 0 until settled; then the opening floor retires */
  const overscan = settled > 0 ? settled : opening.rows;
  const virtualizer = useVirtualizer({
    count: rows.length,
    getScrollElement: () => viewport.current,
    estimateSize: (index) => estimateFor(rows[index]),
    getItemKey: (index) => rows[index]?.key ?? index,
    overscan,
    scrollToFn: scrollTo,
    paddingStart: 56,
    paddingEnd: 28,
    /* short chats never scroll to fix range */
    initialOffset: opening.offset,
    /* rows mount on first render, not a second */
    initialRect: { width: 0, height: window.innerHeight },
    /* height lands with the pin, not later */
    directDomUpdates: true,
    /* pin before paint, not a render later */
    onChange: (instance) => {
      const total = instance.getTotalSize();

      if (total === totalSize.current) {
        return;
      }

      totalSize.current = total;
      pin(instance);
    },
  });

  /* library end-chase would pull readers back down */
  const stop = useCallback(() => {
    unstick();
    virtualizer.cancelScroll();
  }, [unstick, virtualizer]);

  const saveAnchor = useCallback(() => {
    const element = viewport.current;
    const first = virtualizer
      .getVirtualItems()
      .find((item) => item.end > (element?.scrollTop ?? 0));
    const row = first === undefined ? undefined : rows[first.index];

    if (first && row) {
      anchor.current = {
        blockId: anchorId(row),
        offset: first.start - (element?.scrollTop ?? 0),
        firstKey: rows[0]?.key,
      };
    }
  }, [rows, virtualizer]);

  const loadOlder = useCallback(() => {
    saveAnchor();
    void store.loadOlder();
  }, [saveAnchor, store]);

  const toLatest = useCallback(() => {
    follow.current = followLatest();
    void store.load().then(() => pin(virtualizer));
  }, [follow, pin, store, virtualizer]);

  const onScroll = useCallback(() => {
    const element = viewport.current;
    const phase = store.phase();

    if (!element) {
      return;
    }

    read(element, stop);

    /* the server page replaces the snapshot in place */
    if (phase.kind === "syncing") {
      saveAnchor();
    }

    if (
      phase.kind === "ready" &&
      phase.hasOlder &&
      phase.older.kind === "idle" &&
      element.scrollTop < LOAD_OLDER_DISTANCE_PX
    ) {
      loadOlder();
    }
  }, [loadOlder, read, saveAnchor, stop, store]);

  /* keep the reading position when older pages prepend */
  useLayoutEffect(() => {
    const saved = anchor.current;

    if (!saved || saved.firstKey === rows[0]?.key) {
      return;
    }

    anchor.current = null;

    const index = rowIndexOf(rows, saved.blockId);
    const start = virtualizer.measurementsCache[index]?.start;

    if (start !== undefined) {
      virtualizer.scrollToOffset(start - saved.offset);
    }
  }, [rows, virtualizer]);

  const focus = useTranscriptFocus(store, rows, virtualizer, { unstick: stop, reveal });
  const intent = useScrollIntent(stop, press, hold);

  /* content outside the canvas, or a shorter viewport */
  useLayoutEffect(() => {
    const content = column.current;
    const element = viewport.current;

    if (!content || !element) {
      return;
    }

    return observeTranscriptHeights(content, element, () => {
      layoutChanged();
      pin(virtualizer);
    });
  }, [layoutChanged, pin, virtualizer]);

  return {
    viewport,
    column,
    virtualizer,
    canvas: virtualizer.containerRef,
    focus,
    intent,
    loadOlder,
    toLatest,
    onScroll,
    unstick,
  };
}
