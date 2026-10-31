import type { DiffFile, DiffPatch } from "../contract/git/git-contract.ts";
import type { TurnFile } from "../contract/git/turn-patch-contract.ts";
import { DIFF_FILE_PATCH_CAP_BYTES, formatBytes } from "./diff-summary.ts";

/* a file asks for its patch only when it is open and near the screen */
export function patchWanted(view: { open: boolean; visible: boolean }, file: TurnFile): boolean {
  return view.open && view.visible && !file.binary;
}

/* the shared file view takes a patch; until one loads it gets an empty one */
export function withPatch(file: TurnFile, loaded: DiffPatch | null): DiffFile {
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

/* only whole-file adds and deletes are flagged up front */
export function tooLargeNotice(files: readonly TurnFile[]): string | null {
  const large = files.filter((file) => file.too_large).length;

  if (large === 0) {
    return null;
  }

  const limit = formatBytes(DIFF_FILE_PATCH_CAP_BYTES);

  return `${large} ${large === 1 ? "file is" : "files are"} too large to show here (over ${limit} each).`;
}
