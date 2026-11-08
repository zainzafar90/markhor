import type { Tile } from "../attachment-tile.ts";

export type Entry = {
  conversationId: string;
  tile: Tile;
  cancelled: boolean;
  done: Promise<boolean>;
};

type PreviewUrls = Pick<typeof URL, "revokeObjectURL">;

/* frees the preview now; the entry goes once its upload settles */
export function forgetEntry(entries: Map<string, Entry>, urls: PreviewUrls, id: string): void {
  const entry = entries.get(id);

  if (entry?.tile.preview) {
    urls.revokeObjectURL(entry.tile.preview);
  }

  void entry?.done.then(() => entries.delete(id));
}
