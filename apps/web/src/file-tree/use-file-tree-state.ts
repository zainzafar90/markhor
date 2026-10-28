import { useMemo, useState } from "react";

import { deviceStorage } from "../settings/device-storage.ts";
import { buildFileTree, type FileTree, type TreeNode } from "./file-tree-build.ts";
import { timedBuild } from "./file-tree-timing.ts";
import { readExpanded, saveExpanded } from "./file-tree-expanded.ts";
import { filterPaths, type FilterResult } from "./file-tree-filter.ts";
import { folderChain, matchRows, visibleRows } from "./file-tree-rows.ts";
import { compactFileTree } from "./file-tree-compact.ts";
import { compactFolderPaths, remapExpanded } from "./file-tree-expansion.ts";

const NONE_OPEN: ReadonlySet<string> = new Set();

type Held = { key: string; tree: FileTree | null; open: ReadonlySet<string> };

export type FileTreeState = {
  tree: FileTree | null;
  rows: readonly TreeNode[];
  open: ReadonlySet<string>;
  /* null: no filter typed */
  filter: FilterResult | null;
  toggle(path: string): void;
  /* folders above a file open, so it shows */
  reveal(path: string): void;
};

/* open folders are per chat and root, kept on this device */
export function useFileTreeState(
  chatKey: string,
  files: readonly string[] | null,
  query: string,
): FileTreeState {
  const tree = useMemo(
    () => (files === null ? null : timedBuild(() => compactFileTree(buildFileTree(files)))),
    [files],
  );
  const [held, setHeld] = useState<Held>({ key: "", tree: null, open: new Set() });

  if (tree !== null && (held.key !== chatKey || held.tree !== tree)) {
    const open =
      held.key === chatKey
        ? remapExpanded(tree, held.open)
        : readExpanded(deviceStorage(), chatKey, tree);

    setHeld({ key: chatKey, tree, open });
  }

  const open = useMemo(() => {
    if (tree === null || held.key !== chatKey) {
      return NONE_OPEN;
    }

    return remapExpanded(tree, held.open);
  }, [tree, held, chatKey]);
  const filter = useMemo(() => (files === null ? null : filterPaths(files, query)), [files, query]);
  const rows = useMemo(() => {
    if (tree === null) {
      return [];
    }

    return filter === null ? visibleRows(tree, open) : matchRows(tree, new Set(filter.paths));
  }, [tree, open, filter]);

  function keep(next: Set<string>): void {
    saveExpanded(deviceStorage(), chatKey, next);
    setHeld({ key: chatKey, tree, open: next });
  }

  return {
    tree,
    rows,
    open,
    filter,
    toggle: (path) => {
      const next = new Set(open);
      const node = rows.find((row) => row.path === path);

      if (node === undefined) {
        return;
      }

      for (const folder of compactFolderPaths(node)) {
        if (open.has(path)) {
          next.delete(folder);
        } else {
          next.add(folder);
        }
      }

      keep(next);
    },
    reveal: (path) => keep(new Set([...open, ...folderChain(path)])),
  };
}
