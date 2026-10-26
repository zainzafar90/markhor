import type { FileTree, TreeNode } from "./file-tree-build.ts";

/* depth first; only open folders show their children */
export function visibleRows(tree: FileTree, open: ReadonlySet<string>): TreeNode[] {
  const rows: TreeNode[] = [];
  const stack: TreeNode[] = tree.root.children.toReversed();

  for (let node = stack.pop(); node !== undefined; node = stack.pop()) {
    rows.push(node);

    if (node.kind === "dir" && open.has(node.path)) {
      for (let at = node.children.length - 1; at >= 0; at -= 1) {
        const child = node.children[at];

        if (child !== undefined) {
          stack.push(child);
        }
      }
    }
  }

  return rows;
}

function keepMatches(node: TreeNode, matches: ReadonlySet<string>, kept: Set<string>): boolean {
  if (node.kind === "file") {
    return matches.has(node.path);
  }

  let any = false;

  for (const child of node.children) {
    any = keepMatches(child, matches, kept) || any;
  }

  if (any) {
    kept.add(node.path);
  }

  return any;
}

/* matched files under their folders, which show open */
export function matchRows(tree: FileTree, matches: ReadonlySet<string>): TreeNode[] {
  const kept = new Set<string>();

  keepMatches(tree.root, matches, kept);

  return visibleRows(tree, kept).filter((node) => kept.has(node.path) || matches.has(node.path));
}

/* every folder above a file, outermost first */
export function folderChain(path: string): string[] {
  const chain: string[] = [];
  let cut = path.indexOf("/");

  while (cut !== -1) {
    chain.push(path.slice(0, cut));
    cut = path.indexOf("/", cut + 1);
  }

  return chain;
}
