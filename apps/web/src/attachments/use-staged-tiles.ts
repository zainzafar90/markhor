import { useSyncExternalStore } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { Tile } from "./attachment-tile.ts";

export function useStagedTiles(conversationId: string): readonly Tile[] {
  const { staging } = useAppSession();

  return useSyncExternalStore(staging.subscribe, () => staging.tiles(conversationId));
}
