import { useAppSession } from "../../app/app-context.tsx";
import type { Tile } from "../../attachments/attachment-tile.ts";
import { readyRefs } from "../../attachments/staging/staging-tiles.ts";
import { editStagingKey } from "../../attachments/staging/staging-key.ts";
import { useStagedTiles } from "../../attachments/use-staged-tiles.ts";
import { editFilesGate } from "./resend-edit-files.ts";

export function useEditFiles(chat: string, blockId: string) {
  const { staging } = useAppSession();
  const key = editStagingKey(chat, blockId);
  const tiles: readonly Tile[] = useStagedTiles(key);

  return {
    key,
    tiles,
    gate: () => editFilesGate(staging.tiles(key)),
    add: (files: File[]) => staging.add(key, files),
    take: (ids: readonly string[]) => staging.take(key, ids),
    restore: (taken: readonly Tile[]) => void staging.adopt(key, readyRefs(taken)),
    discard: () => staging.tiles(key).forEach((tile) => staging.remove(key, tile.id)),
  };
}
