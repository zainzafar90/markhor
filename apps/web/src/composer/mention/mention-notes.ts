import type { FilesLoad } from "../../files/use-folder-files.ts";
import type { MentionRanked } from "./mention-index.ts";

export function loadNote(load: FilesLoad, offline: boolean): string | null {
  if (load.kind === "loading") {
    return "Listing files…";
  }

  if (load.kind === "failed") {
    return offline ? "Offline: files can't be listed" : `Couldn't list files: ${load.message}`;
  }

  return null;
}

export function cutNote(load: FilesLoad, found: MentionRanked, query: string): string | null {
  if (load.kind !== "ready") {
    return null;
  }

  if (found.entries.length === 0) {
    if (load.truncated) {
      return `No match in the first ${load.count.toLocaleString()} files only`;
    }

    return /\s/.test(query) ? null : "No matching files";
  }

  if (load.truncated) {
    return `Searching the first ${load.count.toLocaleString()} files only`;
  }

  return found.more ? "More matches: keep typing" : null;
}
