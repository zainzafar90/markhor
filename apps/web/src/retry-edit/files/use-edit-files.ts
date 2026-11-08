import { useAppSession } from "../../app/app-context.tsx";
import type { Tile } from "../../attachments/attachment-tile.ts";
import { editStagingKey } from "../../attachments/staging/staging-key.ts";
import { useStagedTiles } from "../../attachments/use-staged-tiles.ts";
import { editFilesGate } from "./resend-edit-files.ts";

/* new files beside an edit, in their own tray */
export function useEditFiles(chat: string, blockId: string) {
  const { staging } = useAppSession();
  const key = editStagingKey(chat, blockId);
  const tiles: readonly Tile[] = useStagedTiles(key);

  return {
    key,
    tiles,
    gate: () => editFilesGate(staging.tiles(key)),
    add: (files: File[]) => staging.add(key, files),
    /* sent: the record owns them now */
    taken: (ids: readonly string[]) => void staging.take(key, ids),
    discard: () => staging.tiles(key).forEach((tile) => staging.remove(key, tile.id)),
  };
}
