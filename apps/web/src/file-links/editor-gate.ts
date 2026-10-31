import type { ApiResult } from "../api/markhor-api.ts";
import type { FileText } from "../contract/workspace/folder-files-contract.ts";

export type FolderVerdict = { kind: "inside" } | { kind: "refused"; message: string };

function refused(message: string): FolderVerdict {
  return { kind: "refused", message };
}

/* the file read refuses `..` and symlinks that leave the folder */
export function checkInsideFolder(read: ApiResult<FileText>): FolderVerdict {
  if (read.kind === "ok") {
    return { kind: "inside" };
  }

  if (read.kind === "unknown") {
    return refused("Could not check the file. Try again.");
  }

  switch (read.error.error) {
    /* a binary file was found inside the folder */
    case "unsupported": {
      return { kind: "inside" };
    }
    case "path_outside_home": {
      return refused("That file resolves outside the chat folder.");
    }
    case "path_not_found": {
      return refused("File not found (it may have moved).");
    }
    default: {
      return refused("Could not check the file. Try again.");
    }
  }
}
