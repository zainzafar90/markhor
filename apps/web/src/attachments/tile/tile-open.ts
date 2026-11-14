import type { AttachmentRef } from "../../contract/workspace/attachment-contract.ts";
import { tileRef, type Tile } from "../attachment-tile.ts";

/* localUrl null: the viewer asks the server */
export type TileOpening = { image: AttachmentRef; localUrl: string | null };

/* images only; staged files have no viewer */
export function tileOpening(tile: Tile): TileOpening | null {
  if (tile.kind !== "image") {
    return null;
  }

  if (tile.state.kind === "ready") {
    return { image: tileRef(tile), localUrl: null };
  }

  return tile.preview === null ? null : { image: tileRef(tile), localUrl: tile.preview };
}
