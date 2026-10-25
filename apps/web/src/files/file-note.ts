import type { FilesLoad } from "./use-folder-files.ts";

export type FileNote = { text: string; retry: boolean };

/* the files menu's one status line */
export function filesNote(load: FilesLoad, empty: boolean, query: string): FileNote | null {
  switch (load.kind) {
    case "idle": {
      return null;
    }
    case "loading": {
      return { text: "Listing files…", retry: false };
    }
    case "failed": {
      return { text: `Couldn't list files: ${load.message}`, retry: true };
    }
    case "ready": {
      if (load.count === 0) {
        return { text: "This folder has no files", retry: false };
      }

      if (empty) {
        return { text: query.trim() === "" ? "No files" : "No matching files", retry: false };
      }

      return load.truncated
        ? { text: `Listing stopped at ${load.count.toLocaleString()} files`, retry: false }
        : null;
    }
  }
}
