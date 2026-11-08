import type { ApiResult } from "../../api/api-result.ts";
import { isUploading, type Tile } from "../../attachments/attachment-tile.ts";
import type { RewindReply } from "../../contract/transfer/rewind-reply-contract.ts";

export type EditFiles = { kind: "ready"; ids: string[] } | { kind: "blocked"; message: string };

export function filesToSend(
  copies: readonly string[],
  fresh: readonly string[],
  text: string | null,
): string[] {
  return text === null ? [...copies] : [...copies, ...fresh];
}

/* a failed or unfinished upload never saves silently */
export function editFilesGate(tiles: readonly Tile[]): EditFiles {
  if (tiles.some(isUploading)) {
    return { kind: "blocked", message: "Wait for the new files to finish uploading." };
  }

  if (tiles.some((tile) => tile.state.kind !== "ready")) {
    return { kind: "blocked", message: "Remove the files that did not upload, then save." };
  }

  return { kind: "ready", ids: tiles.map((tile) => tile.id) };
}

/* a gate that closed after the check: refuse before any record */
export function blockedFiles(message: string): ApiResult<RewindReply> {
  return {
    kind: "rejected",
    status: 409,
    error: { environment_id: null, error: "invalid", message: message.replace(/\.$/, "") },
    retryAfterMs: null,
  };
}
