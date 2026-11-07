import { useVirtualizer } from "@tanstack/react-virtual";
import {
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  type ReactElement,
  type ReactNode,
} from "react";

import { FALLBACK_LINE_HEIGHT, hitScrollIndex, parseLineHeight } from "./file-virtual-math.ts";
import type { HitRange } from "./file-viewer-lines.ts";

const OVERSCAN = 40;

/* mounted rows only; find is limited */
export function VirtualLines(props: {
  count: number;
  line(index: number): ReactNode;
  range: HitRange | null;
  scroller: { current: HTMLElement | null };
}): ReactElement {
  const { count, line, range, scroller } = props;
  const probe = useRef<HTMLDivElement>(null);
  const [rowHeight, setRowHeight] = useState(FALLBACK_LINE_HEIGHT);
  const virtualizer = useVirtualizer({
    count,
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
      virtualizer.scrollToIndex(hitScrollIndex(range, count), { align: "center" });
    }
  }, [virtualizer, range, count]);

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
          {line(row.index)}
        </div>
      ))}
    </div>
  );
}
