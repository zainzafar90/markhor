import type { BlockIndex } from "./transcript-blocks.ts";
import type { TranscriptStore } from "./transcript-store-types.ts";

const ROW_PREFIXES = ["fold:", "turn:"];

/* null when that block is not loaded here */
export function blockAtOrdinal(blocks: BlockIndex, ordinal: number): string | null {
  return blocks.order().find((id) => blocks.get(id)?.ordinal === ordinal) ?? null;
}

/* row key: block id or row prefix */
export function rowOrdinal(blocks: BlockIndex, rowKey: string): number | null {
  const prefix = ROW_PREFIXES.find((each) => rowKey.startsWith(each));
  const id = prefix === undefined ? rowKey : rowKey.slice(prefix.length);

  return blocks.get(id)?.ordinal ?? null;
}

export function topRow(viewport: HTMLElement): HTMLElement | null {
  const top = viewport.getBoundingClientRect().top;

  for (const row of viewport.querySelectorAll<HTMLElement>(".transcript-row[data-block-id]")) {
    if (row.getBoundingClientRect().bottom > top) {
      return row;
    }
  }

  return null;
}

export function topRowOrdinal(viewport: HTMLElement, blocks: BlockIndex): number | null {
  const key = topRow(viewport)?.dataset["blockId"];

  return key === undefined ? null : rowOrdinal(blocks, key);
}

export async function jumpToOrdinal(store: TranscriptStore, ordinal: number): Promise<void> {
  const loaded = blockAtOrdinal(store.blocks, ordinal);

  if (loaded !== null) {
    await store.jumpTo({ blockId: loaded, ordinal });
    return;
  }

  if ((await store.loadAround(ordinal)) !== "applied") {
    return;
  }

  const blockId = blockAtOrdinal(store.blocks, ordinal);

  if (blockId !== null) {
    await store.jumpTo({ blockId, ordinal });
  }
}
