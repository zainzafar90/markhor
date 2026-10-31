import type { Block } from "../contract/run/block-contract.ts";

export const PREVIEW_CHARS = 4_000;

type BlockSource = { order(): readonly string[]; get(id: string): Block | undefined };

export function newestAssistantText(blocks: BlockSource): string | null {
  const order = blocks.order();

  for (let at = order.length - 1; at >= 0; at -= 1) {
    const block = blocks.get(order[at] ?? "");

    if (block?.kind === "assistant_text") {
      return block.text;
    }
  }

  return null;
}

export function previewText(text: string, limit: number): { text: string; cut: boolean } {
  if (text.length <= limit) {
    return { text, cut: false };
  }

  const paragraph = text.lastIndexOf("\n\n", limit);

  return { text: text.slice(0, paragraph >= limit / 2 ? paragraph : limit), cut: true };
}
