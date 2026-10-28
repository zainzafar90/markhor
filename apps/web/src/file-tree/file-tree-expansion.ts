import type { FileTree, TreeNode } from "./file-tree-build.ts";

export function compactFolderPaths(node: TreeNode): string[] {
  const parts = node.name.split("/");
  const prefix = node.path.slice(0, node.path.length - node.name.length);
  const paths: string[] = [];
  let path = prefix;

  for (const part of parts) {
    path += part;
    paths.push(path);
    path += "/";
  }

  return paths;
}

export function remapExpanded(tree: FileTree, open: ReadonlySet<string>): Set<string> {
  const expanded = new Set<string>();
  const stack = [...tree.root.children];

  for (let node = stack.pop(); node !== undefined; node = stack.pop()) {
    if (node.kind !== "dir") {
      continue;
    }

    const paths = compactFolderPaths(node);

    if (paths.some((path) => open.has(path))) {
      for (const path of paths) {
        expanded.add(path);
      }
    }

    stack.push(...node.children);
  }

  return expanded;
}
