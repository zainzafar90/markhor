import { useVirtualizer, type Virtualizer } from "@tanstack/react-virtual";
import { useCallback, useLayoutEffect, useRef, type RefObject } from "react";

import { firstBlockId, rowIndexOf, type TranscriptRow } from "./transcript-rows.ts";
import type { TranscriptStore } from "./transcript-store.ts";
import { useFollowState } from "./use-follow-state.ts";
import { useScrollIntent, type ScrollIntent } from "./use-scroll-intent.ts";
import { useSettledOverscan } from "./use-settled-overscan.ts";
import { useTranscriptFocus } from "./use-transcript-focus.ts";

const LOAD_OLDER_DISTANCE_PX = 800;

const ESTIMATES: Record<string, number> = {
  cmd: 72,
  txt: 140,
  rsn: 44,
  tool: 48,
  run: 12,
  apr: 150,
};

type Anchor = { blockId: string; offset: number; firstKey: string | undefined };

export type TranscriptScroll = {
  viewport: RefObject<HTMLDivElement | null>;
  column: RefObject<HTMLDivElement | null>;
  virtualizer: Virtualizer<HTMLDivElement, Element>;
  canvas(node: HTMLElement | null): void;
  focus: string | null;
  intent: ScrollIntent;
  loadOlder(): void;
  onScroll(): void;
  unstick(): void;
};

const GROUP_HEAD_ESTIMATE = 30;

function estimateFor(row: TranscriptRow | undefined): number {
  if (row?.kind === "group" || row?.kind === "rewound") {
    return GROUP_HEAD_ESTIMATE;
  }

  return ESTIMATES[row === undefined ? "" : (firstBlockId(row).split(":")[0] ?? "")] ?? 80;
}

const anchorId = firstBlockId;

export function useTranscriptScroll(
  store: TranscriptStore,
  rows: readonly TranscriptRow[],
  reveal: (blockId: string) => void,
): TranscriptScroll {
  const viewport = useRef<HTMLDivElement | null>(null);
  const { state: follow, unstick, press, read, layoutChanged } = useFollowState();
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
      }
    },
    [follow],
  );
  const overscan = useSettledOverscan();
  const virtualizer = useVirtualizer({
    count: rows.length,
    getScrollElement: () => viewport.current,
    estimateSize: (index) => estimateFor(rows[index]),
    getItemKey: (index) => rows[index]?.key ?? index,
    overscan,
    paddingStart: 56,
    paddingEnd: 8,
    /* a view opens at its end, so the first render mounts only that */
    initialOffset: Number.MAX_SAFE_INTEGER,
    /* canvas height lands with the pin, not a render later */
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

  /* the library's end-chase would pull a reader back down */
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
  const intent = useScrollIntent(stop, press);

  /* content outside the canvas, or a shorter viewport */
  useLayoutEffect(() => {
    const content = column.current;
    const element = viewport.current;

    if (!content || !element) {
      return;
    }

    const observer = new ResizeObserver(() => {
      layoutChanged();
      pin(virtualizer);
    });

    observer.observe(content);
    observer.observe(element);

    return () => observer.disconnect();
  }, [layoutChanged, pin, virtualizer]);

  return {
    viewport,
    column,
    virtualizer,
    canvas: virtualizer.containerRef,
    focus,
    intent,
    loadOlder,
    onScroll,
    unstick,
  };
}
