import { useVirtualizer } from "@tanstack/react-virtual";
import { useId, useRef, useState, type KeyboardEvent, type ReactElement } from "react";

import type { TreeNode } from "./file-tree-build.ts";
import type { PrefetchHandlers } from "../files/use-file-prefetch.ts";
import { treeKey } from "./file-tree-keys.ts";
import { FileTreeRow } from "./file-tree-row.tsx";

const OVERSCAN = 10;

export type ListProps = {
  rows: readonly TreeNode[];
  open: ReadonlySet<string>;
  selected: string | null;
  dots: ReadonlySet<string>;
  /* a new list starts at the top row */
  resetKey: string;
  /* the filter these rows answer */
  query: string;
  /* 44 on a phone, else 28 */
  rowHeight: number;
  onToggle(path: string): void;
  prefetch(path: string): PrefetchHandlers;
  onOpen(path: string): void;
  onMenu(node: TreeNode, anchor: HTMLElement): void;
};

type Cursor = { key: string; index: number };

function menuAnchor(scroll: HTMLElement | null, id: string): HTMLElement | null {
  return scroll?.querySelector<HTMLElement>(`[id="${CSS.escape(id)}"]`) ?? null;
}

/* only the rows in view mount */
export function FileTreeList(props: ListProps): ReactElement {
  const { rows, rowHeight } = props;
  const scroll = useRef<HTMLDivElement>(null);
  const listId = useId();
  const [cursor, setCursor] = useState<Cursor>({ key: props.resetKey, index: 0 });
  const index = cursor.key === props.resetKey ? Math.min(cursor.index, rows.length - 1) : 0;
  const virtualizer = useVirtualizer({
    count: rows.length,
    getScrollElement: () => scroll.current,
    estimateSize: () => rowHeight,
    getItemKey: (at) => rows[at]?.path ?? at,
    overscan: OVERSCAN,
  });
  const rowId = (at: number): string => `${listId}-${at}`;

  function pick(at: number): void {
    const node = rows[at];

    setCursor({ key: props.resetKey, index: at });

    if (node?.kind === "dir") {
      props.onToggle(node.path);
    } else if (node) {
      props.onOpen(node.path);
    }
  }

  function onKeyDown(event: KeyboardEvent<HTMLDivElement>): void {
    const node = rows[index];

    if (event.key === "ContextMenu" || (event.key === "F10" && event.shiftKey)) {
      const anchor = menuAnchor(scroll.current, rowId(index));

      if (node && anchor) {
        event.preventDefault();
        props.onMenu(node, anchor);
      }

      return;
    }

    const result = treeKey(rows, index, event.key, props.open);

    if (result.kind === "none") {
      return;
    }

    event.preventDefault();

    if (result.kind === "move") {
      setCursor({ key: props.resetKey, index: result.index });
      virtualizer.scrollToIndex(result.index);
    } else if (result.kind === "toggle") {
      props.onToggle(result.path);
    } else {
      props.onOpen(result.path);
    }
  }

  return (
    <div
      ref={scroll}
      className="file-tree-scroll"
      role="tree"
      aria-label="Files"
      data-query={props.query}
      tabIndex={0}
      aria-activedescendant={rows.length > 0 ? rowId(index) : undefined}
      onKeyDown={onKeyDown}
    >
      <div className="file-tree-spacer" style={{ height: virtualizer.getTotalSize() }}>
        {virtualizer.getVirtualItems().map((virtual) => {
          const node = rows[virtual.index];

          return node ? (
            <FileTreeRow
              key={node.path}
              node={node}
              id={rowId(virtual.index)}
              index={virtual.index}
              top={virtual.start}
              height={rowHeight}
              open={props.open.has(node.path)}
              selected={node.path === props.selected}
              active={virtual.index === index}
              dot={props.dots.has(node.path)}
              hover={node.kind === "dir" ? null : props.prefetch(node.path)}
              onPick={pick}
              onMenu={props.onMenu}
            />
          ) : null;
        })}
      </div>
    </div>
  );
}
