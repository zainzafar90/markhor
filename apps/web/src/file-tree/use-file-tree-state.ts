import { useMemo, useState } from "react";

import { deviceStorage } from "../markdown/code-run-setting.ts";
import { buildFileTree, type FileTree, type TreeNode } from "./file-tree-build.ts";
import { timedBuild } from "./file-tree-timing.ts";
import { readExpanded, saveExpanded } from "./file-tree-expanded.ts";
import { filterPaths, type FilterResult } from "./file-tree-filter.ts";
import { folderChain, matchRows, visibleRows } from "./file-tree-rows.ts";

const NONE_OPEN: ReadonlySet<string> = new Set();

type Held = { key: string; open: ReadonlySet<string> };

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
    () => (files === null ? null : timedBuild(() => buildFileTree(files))),
    [files],
  );
  const [held, setHeld] = useState<Held>({ key: "", open: new Set() });

  if (tree !== null && held.key !== chatKey) {
    setHeld({ key: chatKey, open: readExpanded(deviceStorage(), chatKey, tree) });
  }

  const open = held.key === chatKey ? held.open : NONE_OPEN;
  const filter = useMemo(() => (files === null ? null : filterPaths(files, query)), [files, query]);
  const rows = useMemo(() => {
    if (tree === null) {
      return [];
    }

    return filter === null ? visibleRows(tree, open) : matchRows(tree, new Set(filter.paths));
  }, [tree, open, filter]);

  function keep(next: Set<string>): void {
    saveExpanded(deviceStorage(), chatKey, next);
    setHeld({ key: chatKey, open: next });
  }

  return {
    tree,
    rows,
    open,
    filter,
    toggle: (path) => {
      const next = new Set(open);

      if (!next.delete(path)) {
        next.add(path);
      }

      keep(next);
    },
    reveal: (path) => keep(new Set([...open, ...folderChain(path)])),
  };
}
