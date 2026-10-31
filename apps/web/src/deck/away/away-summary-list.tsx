import { useVirtualizer } from "@tanstack/react-virtual";
import { useRef, useState, type ReactElement } from "react";

import { awayListOptions, type AwayItem } from "./away-summary-model.ts";
import { AwaySummaryRow } from "./away-summary-row.tsx";

export function AwaySummaryList(props: {
  items: readonly AwayItem[];
  now: number;
  onOpen(id: string): void;
}): ReactElement {
  const list = useRef<HTMLUListElement>(null);
  const [focused, setFocused] = useState<number | null>(null);
  const virtualizer = useVirtualizer({
    ...awayListOptions(props.items, focused),
    getScrollElement: () => list.current,
  });

  return (
    <ul className="away-list" ref={list} aria-label="Changed chats" tabIndex={0}>
      <li style={{ height: virtualizer.getTotalSize() }} aria-hidden="true" />
      {virtualizer.getVirtualItems().map((virtual) => {
        const item = props.items[virtual.index];

        if (item === undefined) {
          return null;
        }

        return (
          <li
            key={item.entry.key}
            data-index={virtual.index}
            ref={virtualizer.measureElement}
            className="away-list-item"
            style={{ transform: `translateY(${virtual.start}px)` }}
            onFocusCapture={() => {
              setFocused(virtual.index);
              virtualizer.scrollToIndex(virtual.index, { align: "auto" });
            }}
            aria-posinset={virtual.index + 1}
            aria-setsize={props.items.length}
          >
            <AwaySummaryRow item={item} now={props.now} onOpen={() => props.onOpen(item.row.id)} />
          </li>
        );
      })}
    </ul>
  );
}
