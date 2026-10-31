import type { DiffFile, DiffPatch } from "../../contract/git/git-contract.ts";
import type { PrFile } from "../../contract/git/pull-request-detail-contract.ts";

export function prPatchWanted(view: { open: boolean; visible: boolean }, file: PrFile): boolean {
  return view.open && view.visible && !file.binary && !file.too_large;
}

export function prFileAsDiff(file: PrFile, loaded: DiffPatch | null): DiffFile {
  const patch: DiffPatch = file.binary
    ? { kind: "binary" }
    : (loaded ?? { kind: "text", text: "" });

  return {
    path: file.path,
    old_path: file.old_path,
    status: file.status,
    additions: file.additions,
    deletions: file.deletions,
    patch,
  };
}
