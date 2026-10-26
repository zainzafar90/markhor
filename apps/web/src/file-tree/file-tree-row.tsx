import { useRef, type PointerEvent, type ReactElement } from "react";

import type { TreeNode } from "./file-tree-build.ts";
import { splitName } from "./file-tree-name.ts";

const LONG_PRESS_MS = 500;

const INDENT_PX = 14;

export type RowProps = {
  node: TreeNode;
  id: string;
  index: number;
  top: number;
  height: number;
  open: boolean;
  selected: boolean;
  active: boolean;
  dot: boolean;
  onPick(index: number): void;
  onMenu(node: TreeNode, anchor: HTMLElement): void;
};

/* touch holds open the menu a mouse gets by right click */
function useLongPress(open: () => void): {
  onPointerDown(event: PointerEvent): void;
  onPointerEnd(): void;
  /* the click after a long press is not a pick */
  consumed(): boolean;
} {
  const timer = useRef<number | null>(null);
  const fired = useRef(false);

  function cancel(): void {
    if (timer.current !== null) {
      window.clearTimeout(timer.current);
      timer.current = null;
    }
  }

  return {
    onPointerDown: (event) => {
      if (event.pointerType === "touch") {
        cancel();
        fired.current = false;
        timer.current = window.setTimeout(() => {
          fired.current = true;
          open();
        }, LONG_PRESS_MS);
      }
    },
    onPointerEnd: cancel,
    consumed: () => {
      const was = fired.current;

      fired.current = false;

      return was;
    },
  };
}

export function FileTreeRow(props: RowProps): ReactElement {
  const { node } = props;
  const element = useRef<HTMLDivElement>(null);
  const name = splitName(node.name);
  const press = useLongPress(() => {
    if (element.current) {
      props.onMenu(node, element.current);
    }
  });

  return (
    <div
      ref={element}
      id={props.id}
      role="treeitem"
      aria-level={node.depth + 1}
      aria-expanded={node.kind === "dir" ? props.open : undefined}
      aria-selected={props.selected}
      data-active={props.active}
      data-kind={node.kind}
      className="file-tree-row"
      style={{
        height: props.height,
        transform: `translateY(${props.top}px)`,
        paddingInlineStart: `calc(var(--space-2) + ${node.depth * INDENT_PX}px)`,
      }}
      onClick={() => {
        if (!press.consumed()) {
          props.onPick(props.index);
        }
      }}
      onContextMenu={(event) => {
        event.preventDefault();
        props.onMenu(node, event.currentTarget);
      }}
      onPointerDown={press.onPointerDown}
      onPointerUp={press.onPointerEnd}
      onPointerLeave={press.onPointerEnd}
      onPointerCancel={press.onPointerEnd}
    >
      <span className="file-tree-chevron" aria-hidden="true" data-open={props.open}>
        {node.kind === "dir" ? "›" : ""}
      </span>
      <span className="file-tree-name" title={node.path}>
        <span className="file-tree-name-head">{name.head}</span>
        <span className="file-tree-name-tail">{name.tail}</span>
      </span>
      {props.dot && (
        <span className="file-tree-dot" role="img" aria-label="Changed by the last turn" />
      )}
    </div>
  );
}
