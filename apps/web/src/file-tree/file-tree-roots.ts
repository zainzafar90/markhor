import { allowReferenceRoot } from "../composer/mention/mention-drag.ts";
import type { RootId } from "../contract/workspace/folder-files-contract.ts";
import type { ReferenceDir } from "../contract/workspace/project-contract.ts";
import { mentionPath } from "../files/file-actions.ts";

export type TreeRoot = { id: RootId; label: string; readOnly: boolean };

function folderName(path: string): string {
  const parts = path.split("/").filter((part) => part !== "");

  return parts[parts.length - 1] ?? path;
}

/* chat folder first; references keyed by path */
export function treeRoots(references: readonly ReferenceDir[]): TreeRoot[] {
  const roots: TreeRoot[] = [{ id: null, label: "This chat", readOnly: false }];

  for (const reference of references) {
    roots.push({ id: reference.path, label: folderName(reference.path), readOnly: true });
  }

  return roots;
}

/* null: a reference root not yet known; drops accept it after */
export function treeMention(root: string | null, rootId: RootId, path: string): string | null {
  if (rootId === null || root === null) {
    return rootId === null ? path : null;
  }

  allowReferenceRoot(root);

  return mentionPath(root, rootId, path);
}
