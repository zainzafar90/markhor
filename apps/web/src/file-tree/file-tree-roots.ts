import type { RootId } from "../contract/folder-files-contract.ts";
import type { ReferenceDir } from "../contract/project-contract.ts";

export type TreeRoot = { id: RootId; label: string; readOnly: boolean };

function folderName(path: string): string {
  const parts = path.split("/").filter((part) => part !== "");

  return parts[parts.length - 1] ?? path;
}

/* the chat folder first; reference folders are keyed by path */
export function treeRoots(references: readonly ReferenceDir[]): TreeRoot[] {
  const roots: TreeRoot[] = [{ id: null, label: "This chat", readOnly: false }];

  for (const reference of references) {
    const hint = reference.hint?.trim() ?? "";

    roots.push({
      id: reference.path,
      label: hint === "" ? folderName(reference.path) : hint,
      readOnly: true,
    });
  }

  return roots;
}
