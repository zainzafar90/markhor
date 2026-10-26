export type TreeNode = {
  name: string;
  /* a file keeps the listed string; a folder has no trailing slash */
  path: string;
  depth: number;
  kind: "dir" | "file";
  children: TreeNode[];
};

export type FileTree = { root: TreeNode; files: number; dirs: number };

/* files share it: no array per file at 25,000 paths */
const NO_CHILDREN: TreeNode[] = [];

function folderOf(
  path: string,
  folders: Map<string, TreeNode>,
  root: TreeNode,
  counted: { dirs: number },
): TreeNode {
  if (path === "") {
    return root;
  }

  const known = folders.get(path);

  if (known !== undefined) {
    return known;
  }

  const cut = path.lastIndexOf("/");
  const parent = folderOf(cut === -1 ? "" : path.slice(0, cut), folders, root, counted);
  const made: TreeNode = {
    name: path.slice(cut + 1),
    path,
    depth: parent.depth + 1,
    kind: "dir",
    children: [],
  };

  parent.children.push(made);
  folders.set(path, made);
  counted.dirs += 1;

  return made;
}

/* folders first, then files; names compare without case */
function sortChildren(node: TreeNode): void {
  const keyed = node.children.map((child) => ({
    child,
    rank: child.kind === "dir" ? 0 : 1,
    key: child.name.toLowerCase(),
  }));

  keyed.sort((one, two) => {
    if (one.rank !== two.rank) {
      return one.rank - two.rank;
    }

    if (one.key !== two.key) {
      return one.key < two.key ? -1 : 1;
    }

    return one.child.name < two.child.name ? -1 : 1;
  });

  node.children = keyed.map((entry) => entry.child);

  for (const child of node.children) {
    if (child.kind === "dir") {
      sortChildren(child);
    }
  }
}

/* one pass over the listed paths; no per-folder requests */
export function buildFileTree(paths: readonly string[]): FileTree {
  const root: TreeNode = { name: "", path: "", depth: -1, kind: "dir", children: [] };
  const folders = new Map<string, TreeNode>();
  const counted = { dirs: 0 };

  for (const path of paths) {
    const cut = path.lastIndexOf("/");
    const parent = folderOf(cut === -1 ? "" : path.slice(0, cut), folders, root, counted);

    parent.children.push({
      name: path.slice(cut + 1),
      path,
      depth: parent.depth + 1,
      kind: "file",
      children: NO_CHILDREN,
    });
  }

  sortChildren(root);

  return { root, files: paths.length, dirs: counted.dirs };
}
