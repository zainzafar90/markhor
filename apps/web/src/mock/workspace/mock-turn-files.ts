import type { DiffFile } from "../../contract/git/git-contract.ts";
import type { TurnFile } from "../../contract/git/turn-patch-contract.ts";

/* the list entry: the seeded file without its patch */
export function listed(file: DiffFile): TurnFile {
  return {
    path: file.path,
    old_path: file.old_path,
    status: file.status,
    additions: file.additions,
    deletions: file.deletions,
    binary: file.patch.kind === "binary",
    too_large: file.patch.kind === "too_large",
  };
}

/* stands in for the end tree: changes when the files do */
export function treeOf(files: readonly DiffFile[]): string {
  let hash = 0;

  for (const char of JSON.stringify(files)) {
    hash = (Math.imul(hash, 31) + char.charCodeAt(0)) >>> 0;
  }

  return hash.toString(16).padStart(40, "0");
}
