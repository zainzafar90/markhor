import { useLayoutEffect, useRef, useState } from "react";
import { useVirtualizer } from "@tanstack/react-virtual";
import { recordStable } from "./baseline-metrics";
import type { TranscriptBlock } from "./transcript-contract";
import type { useHistoryPages } from "./use-history-pages";

export function useTranscriptScroll(
  blocks: TranscriptBlock[],
  fixture: string,
  history: ReturnType<typeof useHistoryPages>,
) {
  const viewport = useRef<HTMLDivElement>(null);
  const anchor = useRef<{ id: string; top: number } | null>(null);
  const initialized = useRef(false);
  const [notice, setNotice] = useState("");
  const virtualizer = useVirtualizer({
    count: blocks.length,
    getScrollElement: () => viewport.current,
    estimateSize: (index) => (blocks[index].seq % 2 === 0 ? 60 : 240),
    getItemKey: (index) => blocks[index].id,
    overscan: 4,
  });

  useLayoutEffect(() => {
    if (!blocks.length || !viewport.current) {
      return;
    }
    if (!initialized.current) {
      initialized.current = true;
      recordStable(fixture);
      virtualizer.scrollToIndex(blocks.length - 1, { align: "end" });
    }
    const saved = anchor.current;
    if (saved) {
      const index = blocks.findIndex((block) => block.id === saved.id);
      virtualizer.scrollToIndex(index, { align: "start" });
      requestAnimationFrame(() =>
        requestAnimationFrame(() => {
          const row = viewport.current?.querySelector(`[data-block-id="${saved.id}"]`);
          if (row && viewport.current) {
            viewport.current.scrollTop += row.getBoundingClientRect().top - saved.top;
          }
        }),
      );
      anchor.current = null;
    }
  }, [blocks[0]?.id, blocks.length, virtualizer]);

  async function loadOlder() {
    const boundary = viewport.current?.getBoundingClientRect().top ?? 0;
    const visible = Array.from(
      viewport.current?.querySelectorAll<HTMLElement>("[data-block-id]") ?? [],
    ).find((row) => row.getBoundingClientRect().bottom > boundary);
    const pages = history.data?.pages ?? [];
    if (
      pages.length === 4 &&
      pages.at(-1)?.blocks.some((block) => block.id === visible?.dataset.blockId)
    ) {
      setNotice("Scroll toward older messages before loading more history.");
      return;
    }
    setNotice("");
    if (visible) {
      anchor.current = { id: visible.dataset.blockId!, top: visible.getBoundingClientRect().top };
    }
    await history.fetchPreviousPage();
  }

  return { viewport, virtualizer, notice, loadOlder };
}
