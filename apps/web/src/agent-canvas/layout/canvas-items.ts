import { isPageFile } from "../../agent-pages/page-rule.ts";
import type { ShownArtifact } from "../../agent-show/artifacts/artifacts-changed-list.ts";

export type CanvasItem = {
  /* unique per tile: de-duplicated by path */
  path: string;
  name: string;
  kind: "page" | "image";
  turn: number;
  ordinal: number;
  slot: number;
  from: string | null;
  /* newest card: a change refreshes the tile */
  blockId: string;
};

type Placement = Pick<CanvasItem, "turn" | "ordinal" | "slot">;

export type PlacementMemory = ReadonlyMap<string, Placement>;

export const NO_PLACEMENTS: PlacementMemory = new Map();

/* two tiles make a board worth opening */
const CANVAS_MIN_ITEMS = 2;

export function hasCanvas(items: readonly unknown[]): boolean {
  return items.length >= CANVAS_MIN_ITEMS;
}

function kindOf(entry: ShownArtifact): CanvasItem["kind"] | null {
  if (entry.kind === "image") {
    return "image";
  }

  return isPageFile(entry) ? "page" : null;
}

/* the Shown group, minus plain files */
export function canvasItemsOf(shown: readonly ShownArtifact[]): CanvasItem[] {
  const items: CanvasItem[] = [];

  for (const entry of shown) {
    const kind = kindOf(entry);

    if (kind !== null) {
      items.push({
        path: entry.path,
        name: entry.name,
        kind,
        turn: entry.turn,
        ordinal: entry.ordinal,
        slot: entry.slot,
        from: entry.from,
        blockId: entry.blockId,
      });
    }
  }

  return items;
}

function byPlace(a: Placement, b: Placement): number {
  return a.turn - b.turn || a.ordinal - b.ordinal || a.slot - b.slot;
}

/* a path shown again keeps its first place */
export function placeItems(
  items: readonly CanvasItem[],
  memory: PlacementMemory,
): { items: CanvasItem[]; memory: PlacementMemory } {
  const next = new Map(memory);
  const placed = items.map((item) => {
    const kept = memory.get(item.path) ?? item;
    const place: Placement = { turn: kept.turn, ordinal: kept.ordinal, slot: kept.slot };

    next.set(item.path, place);

    return { ...item, ...place };
  });

  return { items: placed.toSorted(byPlace), memory: next };
}
