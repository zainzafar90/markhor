import { useVirtualizer, type Virtualizer } from "@tanstack/react-virtual";
import { useCallback, useLayoutEffect, useRef, type RefObject } from "react";

import type { GroupSlot } from "./tool-groups.ts";
import { keepsFollowing, type FollowState } from "./transcript-follow.ts";
import type { TranscriptStore } from "./transcript-store.ts";
import { useScrollIntent, type ScrollIntent } from "./use-scroll-intent.ts";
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

type Anchor = { key: string; offset: number; firstKey: string | undefined };

export type TranscriptScroll = {
  viewport: RefObject<HTMLDivElement | null>;
  column: RefObject<HTMLDivElement | null>;
  virtualizer: Virtualizer<HTMLDivElement, Element>;
  canvas(node: HTMLElement | null): void;
  focus: string | null;
  intent: ScrollIntent;
  loadOlder(): void;
  onScroll(): void;
};

const GROUP_HEAD_ESTIMATE = 30;

function estimateFor(blockId: string | undefined, slot: GroupSlot | undefined): number {
  if (slot?.kind === "member") {
    return 0;
  }

  if (slot?.kind === "head") {
    return GROUP_HEAD_ESTIMATE;
  }

  return ESTIMATES[blockId?.split(":")[0] ?? ""] ?? 80;
}

export function useTranscriptScroll(
  store: TranscriptStore,
  order: readonly string[],
  slots: ReadonlyMap<string, GroupSlot>,
): TranscriptScroll {
  const viewport = useRef<HTMLDivElement | null>(null);
  const follow = useRef<FollowState>({ stuck: true, lastTop: null });
  const anchor = useRef<Anchor | null>(null);
  const column = useRef<HTMLDivElement | null>(null);
  const totalSize = useRef(0);
  /* a command: drops the library's pending clamp retry */
  const pin = useCallback((instance: Virtualizer<HTMLDivElement, Element>) => {
    const element = viewport.current;

    if (element && follow.current.stuck) {
      instance.scrollToEnd();
      follow.current.lastTop = element.scrollTop;
    }
  }, []);
  const virtualizer = useVirtualizer({
    count: order.length,
    getScrollElement: () => viewport.current,
    estimateSize: (index) => estimateFor(order[index], slots.get(order[index] ?? "")),
    getItemKey: (index) => order[index] ?? index,
    overscan: 6,
    paddingStart: 56,
    paddingEnd: 8,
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

  const saveAnchor = useCallback(() => {
    const element = viewport.current;
    const first = virtualizer
      .getVirtualItems()
      .find((item) => item.end > (element?.scrollTop ?? 0));

    if (first) {
      anchor.current = {
        key: String(first.key),
        offset: first.start - (element?.scrollTop ?? 0),
        firstKey: order[0],
      };
    }
  }, [order, virtualizer]);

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

    follow.current = {
      stuck: keepsFollowing(follow.current, element),
      lastTop: element.scrollTop,
    };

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
  }, [loadOlder, saveAnchor, store]);

  /* keep the reading position when older pages prepend */
  useLayoutEffect(() => {
    const saved = anchor.current;

    if (!saved || saved.firstKey === order[0]) {
      return;
    }

    anchor.current = null;

    const index = order.indexOf(saved.key);
    const start = virtualizer.measurementsCache[index]?.start;

    if (start !== undefined) {
      virtualizer.scrollToOffset(start - saved.offset);
    }
  }, [order, virtualizer]);

  const unstick = useCallback(() => {
    follow.current.stuck = false;
  }, []);
  const focus = useTranscriptFocus(store, order, virtualizer, unstick);
  const intent = useScrollIntent(unstick);

  /* parts outside the canvas render on their own */
  useLayoutEffect(() => {
    const content = column.current;

    if (!content) {
      return;
    }

    const observer = new ResizeObserver(() => pin(virtualizer));

    observer.observe(content);

    return () => observer.disconnect();
  }, [pin, virtualizer]);

  return {
    viewport,
    column,
    virtualizer,
    canvas: virtualizer.containerRef,
    focus,
    intent,
    loadOlder,
    onScroll,
  };
}
