import type { TreeNode } from "./file-tree-build.ts";

export type TreeKeyResult =
  | { kind: "move"; index: number }
  | { kind: "toggle"; path: string }
  | { kind: "open"; path: string }
  | { kind: "none" };

const NONE: TreeKeyResult = { kind: "none" };

function parentIndex(rows: readonly TreeNode[], at: number): number {
  const depth = rows[at]?.depth ?? 0;

  for (let index = at - 1; index >= 0; index -= 1) {
    if ((rows[index]?.depth ?? 0) < depth) {
      return index;
    }
  }

  return at;
}

function clamp(rows: readonly TreeNode[], index: number): TreeKeyResult {
  return { kind: "move", index: Math.min(Math.max(index, 0), rows.length - 1) };
}

/* the WAI-ARIA tree keys, as data */
export function treeKey(
  rows: readonly TreeNode[],
  at: number,
  key: string,
  open: ReadonlySet<string>,
): TreeKeyResult {
  const node = rows[at];

  if (node === undefined) {
    return NONE;
  }

  const isOpen = node.kind === "dir" && open.has(node.path);

  switch (key) {
    case "ArrowDown": {
      return clamp(rows, at + 1);
    }
    case "ArrowUp": {
      return clamp(rows, at - 1);
    }
    case "Home": {
      return clamp(rows, 0);
    }
    case "End": {
      return clamp(rows, rows.length - 1);
    }
    case "ArrowRight": {
      if (node.kind !== "dir") {
        return NONE;
      }

      return isOpen ? clamp(rows, at + 1) : { kind: "toggle", path: node.path };
    }
    case "ArrowLeft": {
      return isOpen ? { kind: "toggle", path: node.path } : clamp(rows, parentIndex(rows, at));
    }
    case "Enter":
    case " ": {
      return node.kind === "dir"
        ? { kind: "toggle", path: node.path }
        : { kind: "open", path: node.path };
    }
    default: {
      return NONE;
    }
  }
}
