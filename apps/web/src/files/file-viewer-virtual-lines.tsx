import { useVirtualizer } from "@tanstack/react-virtual";
import { useEffect, useLayoutEffect, useRef, useState, type ReactElement } from "react";

import { CodeLines } from "../markdown/code/markdown-code-view.tsx";
import type { CodeLine } from "../markdown/parse/markdown-tree.ts";
import { FALLBACK_LINE_HEIGHT, hitScrollIndex, parseLineHeight } from "./file-virtual-math.ts";
import type { HitRange } from "./file-viewer-lines.ts";

const OVERSCAN = 40;

export function VirtualLines(props: {
  lines: readonly CodeLine[];
  range: HitRange | null;
  scroller: { current: HTMLElement | null };
}): ReactElement {
  const { lines, range, scroller } = props;
  const probe = useRef<HTMLDivElement>(null);
  const [rowHeight, setRowHeight] = useState(FALLBACK_LINE_HEIGHT);
  const virtualizer = useVirtualizer({
    count: lines.length,
    getScrollElement: () => scroller.current,
    estimateSize: () => rowHeight,
    overscan: OVERSCAN,
  });

  useLayoutEffect(() => {
    if (probe.current) {
      setRowHeight(parseLineHeight(getComputedStyle(probe.current).lineHeight));
    }
  }, []);

  useEffect(() => {
    virtualizer.measure();
  }, [virtualizer, rowHeight]);

  useEffect(() => {
    if (range !== null) {
      virtualizer.scrollToIndex(hitScrollIndex(range, lines.length), { align: "center" });
    }
  }, [virtualizer, range, lines.length]);

  return (
    <div
      ref={probe}
      className="md-code-pre file-vlines"
      style={{ height: virtualizer.getTotalSize() }}
    >
      {virtualizer.getVirtualItems().map((row) => (
        <div
          key={row.key}
          className="file-vline"
          data-hit={range !== null && row.index >= range.first && row.index <= range.last}
          style={{ height: rowHeight, transform: `translateY(${row.start}px)` }}
        >
          <CodeLines lines={[lines[row.index] ?? []]} />
        </div>
      ))}
    </div>
  );
}
