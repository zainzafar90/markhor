import type { FileEdit, ReadOnlyReason } from "../contract/workspace/folder-files-contract.ts";
import type { ViewerKind } from "../files/file-viewer-kind.ts";

const NOTES: Record<ReadOnlyReason, string> = {
  edits_disabled: "File edits are turned off for this server. Turn them on in Settings.",
  mixed_line_endings:
    "Read-only: this file mixes line endings, so a save could change lines you did not touch.",
  invalid_utf8: "Read-only: this file is not valid UTF-8, so a save could damage it.",
  binary: "Read-only: this is a binary file.",
  too_large: "Read-only: files over 1 MiB are too large to edit here.",
  symlink: "Read-only: this path goes through a symlink.",
  hard_link: "Read-only: this file has other hard links, which a save would split.",
  reference_root: "Read-only: reference folders are never edited.",
  git_folder: "Read-only: files inside .git are never edited.",
};

export function editNote(edit: FileEdit): string | null {
  return edit.kind === "editable" ? null : NOTES[edit.reason];
}

export function canEdit(edit: FileEdit, kind: ViewerKind): boolean {
  return edit.kind === "editable" && kind !== "image" && kind !== "font" && kind !== "audio";
}
