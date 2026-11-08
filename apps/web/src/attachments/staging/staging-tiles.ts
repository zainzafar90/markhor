import type { AttachmentRef } from "../../contract/workspace/attachment-contract.ts";
import { isSendable, tileRef, type Tile } from "../attachment-tile.ts";

/* finished uploads: what a saved draft keeps */
export function readyRefs(tiles: readonly Tile[] | undefined): AttachmentRef[] {
  return (tiles ?? []).filter((tile) => tile.state.kind === "ready").map(tileRef);
}

/* sibling files already settled, for the combined limits */
export function settledOthers(tiles: readonly Tile[] | undefined, id: string): Tile[] {
  return (tiles ?? []).filter(
    (tile) => tile.id !== id && isSendable(tile) && tile.state.kind !== "preparing",
  );
}
