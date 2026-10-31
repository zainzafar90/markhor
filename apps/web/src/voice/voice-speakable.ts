import { withoutSecrets } from "../errors/error-secrets.ts";
import { codeText, type MdBlock, type MdDocument } from "../markdown/parse/markdown-tree.ts";
import { inlineSpeech } from "./voice-speakable-text.ts";

/* blockIndex is the top level block, for the highlight; -1 marks no block */
export type Segment = { blockId: string; blockIndex: number; text: string };

export type SpeakableBlock = { segments: Segment[]; proseChars: number; codeChars: number };

export const MOSTLY_CODE = "This reply is mostly code; it's on screen.";

export const REST_ON_SCREEN = "The rest of this reply is on screen.";

/* prose under this share of the reply counts as mostly code */
const PROSE_SHARE = 0.25;

type Walk = { blockId: string; blockIndex: number; out: SpeakableBlock };

function plural(count: number, noun: string): string {
  return `${count} ${noun}${count === 1 ? "" : "s"}`;
}

function say(walk: Walk, text: string): void {
  const spoken = withoutSecrets(text).replace(/\s+/g, " ").trim();

  if (spoken === "") {
    return;
  }

  walk.out.segments.push({ blockId: walk.blockId, blockIndex: walk.blockIndex, text: spoken });
}

function sayProse(walk: Walk, text: string): void {
  const before = walk.out.segments.length;

  say(walk, text);

  const added = walk.out.segments[before];

  walk.out.proseChars += added === undefined ? 0 : added.text.length;
}

function walkBlocks(blocks: readonly MdBlock[], walk: Walk): void {
  for (const block of blocks) {
    walkBlock(block, walk);
  }
}

function walkList(block: Extract<MdBlock, { kind: "list" }>, walk: Walk): void {
  block.items.forEach((item, index) => {
    const number = (block.start ?? 1) + index;
    const first = item.children[0];
    const lead = first?.kind === "paragraph" ? inlineSpeech(first.children) : "";

    sayProse(walk, block.ordered && lead !== "" ? `${number}. ${lead}` : lead);
    walkBlocks(first?.kind === "paragraph" ? item.children.slice(1) : item.children, walk);
  });
}

function walkBlock(block: MdBlock, walk: Walk): void {
  switch (block.kind) {
    case "paragraph":
    case "heading": {
      sayProse(walk, inlineSpeech(block.children));
      return;
    }
    case "list": {
      walkList(block, walk);
      return;
    }
    case "blockquote":
    case "callout": {
      walkBlocks(block.children, walk);
      return;
    }
    case "details": {
      sayProse(walk, inlineSpeech(block.summary));
      return;
    }
    case "code": {
      walk.out.codeChars += codeText(block.lines).length;
      say(walk, `code, ${plural(block.lines.length, "line")}, skipped`);
      return;
    }
    case "table": {
      say(walk, `a table, ${plural(block.rows.length, "row")}`);
      return;
    }
    case "diagram": {
      walk.out.codeChars += block.source.length;
      say(walk, "a diagram, skipped");
      return;
    }
    case "math": {
      say(walk, "a formula, skipped");
      return;
    }
    case "footnotes":
    case "thematic_break": {
      return;
    }
  }
}

/* one markdown block of a reply as pieces to say; pure */
export function speakableBlock(doc: MdDocument, blockId: string): SpeakableBlock {
  const out: SpeakableBlock = { segments: [], proseChars: 0, codeChars: 0 };

  doc.blocks.forEach((block, blockIndex) => walkBlock(block, { blockId, blockIndex, out }));

  if (doc.omitted > 0) {
    out.segments.push({ blockId, blockIndex: -1, text: REST_ON_SCREEN });
  }

  return out;
}

/* the whole reply: mostly code is one line, never a code dump */
export function speakableReply(blocks: readonly SpeakableBlock[]): Segment[] {
  const prose = blocks.reduce((sum, block) => sum + block.proseChars, 0);
  const code = blocks.reduce((sum, block) => sum + block.codeChars, 0);
  const first = blocks[0]?.segments[0];

  if (first !== undefined && code > 0 && prose < (prose + code) * PROSE_SHARE) {
    return [{ blockId: first.blockId, blockIndex: -1, text: MOSTLY_CODE }];
  }

  return blocks.flatMap((block) => block.segments);
}
