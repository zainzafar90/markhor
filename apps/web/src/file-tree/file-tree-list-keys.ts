import type { TreeNode } from "./file-tree-build.ts";
import { treeKey } from "./file-tree-keys.ts";

export type TreeKeyEvent = { key: string; shiftKey: boolean; preventDefault(): void };

export type TreeKeyEffects = {
  move(index: number): void;
  toggle(path: string): void;
  open(path: string): void;
  /* false: no row element to anchor on */
  menu(node: TreeNode): boolean;
};

type TreeKeyView = { rows: readonly TreeNode[]; index: number; open: ReadonlySet<string> };

function asksForMenu(event: TreeKeyEvent): boolean {
  return event.key === "ContextMenu" || (event.key === "F10" && event.shiftKey);
}

export function handleTreeKey(
  view: TreeKeyView,
  event: TreeKeyEvent,
  effects: TreeKeyEffects,
): void {
  const node = view.rows[view.index];

  if (asksForMenu(event)) {
    if (node && effects.menu(node)) {
      event.preventDefault();
    }

    return;
  }

  const result = treeKey(view.rows, view.index, event.key, view.open);

  if (result.kind === "none") {
    return;
  }

  event.preventDefault();

  if (result.kind === "move") {
    effects.move(result.index);
  } else if (result.kind === "toggle") {
    effects.toggle(result.path);
  } else {
    effects.open(result.path);
  }
}
