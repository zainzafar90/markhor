import { OPEN, closes } from "./fence-language.ts";

export type FencedBlock = { language: string; code: string; start: number };

export const MAX_PREVIEW_BLOCKS = 3;

/* only closed blocks, so typing never flickers */
export function fencedBlocks(text: string): FencedBlock[] {
  const blocks: FencedBlock[] = [];
  let open: { marker: string; language: string; start: number; body: string[] } | null = null;
  let offset = 0;

  for (const line of text.split("\n")) {
    const match = OPEN.exec(line);

    if (open === null && match) {
      open = { marker: match[2] ?? "", language: match[3] ?? "", start: offset, body: [] };
    } else if (open !== null && closes(line, open.marker)) {
      blocks.push({ language: open.language, code: open.body.join("\n"), start: open.start });
      open = null;
    } else if (open !== null) {
      open.body.push(line);
    }

    offset += line.length + 1;
  }

  return blocks.slice(0, MAX_PREVIEW_BLOCKS);
}
