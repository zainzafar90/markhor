import { useRef, type ReactElement } from "react";

import { CaretIcon, FileIcon, FolderIcon } from "../art/icon.tsx";
import type { PrefetchHandlers } from "../files/file-prefetch-handlers.ts";
import { useLongPress } from "../ui/use-long-press.ts";
import type { TreeNode } from "./file-tree-build.ts";
import { writeMentionDrag } from "../composer/mention/mention-drag.ts";
import { splitName } from "./file-tree-name.ts";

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
  link: boolean;
  hover: PrefetchHandlers | null;
  /* null: no mentionable name yet */
  mention(path: string): string | null;
  onPick(index: number): void;
  onMenu(node: TreeNode, anchor: HTMLElement): void;
};

export function FileTreeRow(props: RowProps): ReactElement {
  const { node } = props;
  const element = useRef<HTMLDivElement>(null);
  const name = splitName(node.name);
  const hold = useLongPress(() => {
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
      draggable
      onDragStart={(event) => {
        const path = props.mention(node.path);

        if (path === null) {
          event.preventDefault();
        } else {
          writeMentionDrag(event.dataTransfer, path, node.kind);
        }
      }}
      style={{
        height: props.height,
        transform: `translateY(${props.top}px)`,
        paddingInlineStart: `calc(var(--space-2) + ${node.depth * INDENT_PX}px)`,
      }}
      onPointerEnter={props.hover?.onPointerEnter}
      onPointerLeave={props.hover?.onPointerLeave}
      onClick={() => props.onPick(props.index)}
      onContextMenu={(event) => {
        event.preventDefault();
        props.onMenu(node, event.currentTarget);
      }}
      {...hold}
    >
      <span className="file-tree-chevron" aria-hidden="true" data-open={props.open}>
        {node.kind === "dir" && <CaretIcon size={11} />}
      </span>
      <span className="file-tree-icon" aria-hidden="true">
        {node.kind === "dir" ? <FolderIcon size={14} /> : <FileIcon size={14} />}
      </span>
      <span className="file-tree-name" title={node.path}>
        <span className="file-tree-name-head">{name.head}</span>
        <span className="file-tree-name-tail">{name.tail}</span>
      </span>
      {props.link && (
        <span className="file-tree-link" role="img" aria-label="Symbolic link">
          link
        </span>
      )}
      {props.dot && (
        <span className="file-tree-dot" role="img" aria-label="Changed by the last turn" />
      )}
    </div>
  );
}
