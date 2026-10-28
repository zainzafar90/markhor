import type { FileTree, TreeNode } from "./file-tree-build.ts";

function compactNode(node: TreeNode, depth: number): TreeNode {
  let current = node;
  let name = node.name;

  while (current.kind === "dir" && current.children.length === 1) {
    const child = current.children[0];

    if (child?.kind !== "dir") {
      break;
    }

    current = child;
    name += `/${child.name}`;
  }

  return {
    ...current,
    name,
    depth,
    children: current.children.map((child) => compactNode(child, depth + 1)),
  };
}

export function compactFileTree(tree: FileTree): FileTree {
  return {
    ...tree,
    root: { ...tree.root, children: tree.root.children.map((node) => compactNode(node, 0)) },
  };
}
