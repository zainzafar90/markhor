import type { Block } from "../../contract/run/block-contract.ts";
import { isTurnPrompt } from "../../steer/steer-status.ts";
import { fileNameOf } from "../show-file-name.ts";
import { readShowFile } from "../show-tool-output.ts";

const PROMPT_CHARS = 60;

export type Artifact = {
  path: string;
  name: string;
  /* empty at the chat folder's root */
  folder: string;
  kind: "image" | "file";
  size: number;
  caption: string | null;
  /* opening line of the message that began the turn */
  from: string | null;
  blockId: string;
  ordinal: number;
};

export function promptLine(text: string): string | null {
  const line = text
    .split("\n")
    .map((part) => part.trim())
    .find((part) => part !== "");

  if (line === undefined) {
    return null;
  }

  const letters = [...line];

  if (letters.length <= PROMPT_CHARS) {
    return line;
  }

  return `${letters
    .slice(0, PROMPT_CHARS - 1)
    .join("")
    .trimEnd()}…`;
}

export function folderOf(path: string): string {
  const slash = path.lastIndexOf("/");

  return slash < 0 ? "" : path.slice(0, slash);
}

type Card = { block: Extract<Block, { kind: "tool" }>; from: string | null };

function cardsOf(blocks: readonly Block[]): Card[] {
  const cards: Card[] = [];
  let from: string | null = null;

  for (const block of blocks) {
    if (block.rewound !== undefined) {
      continue;
    }

    if (isTurnPrompt(block)) {
      from = promptLine(block.text);
    } else if (block.kind === "tool" && readShowFile(block) !== null) {
      cards.push({ block, from });
    }
  }

  return cards;
}

/* newest card first; a path counts once, at its latest card */
export function artifactsOf(blocks: readonly Block[]): Artifact[] {
  const seen = new Set<string>();
  const found: Artifact[] = [];

  for (const { block, from } of cardsOf(blocks).reverse()) {
    const shown = readShowFile(block);

    for (const file of shown?.files ?? []) {
      if (seen.has(file.path)) {
        continue;
      }

      seen.add(file.path);
      found.push({
        ...file,
        name: fileNameOf(file.path),
        folder: folderOf(file.path),
        caption: shown?.caption ?? null,
        from,
        blockId: block.block_id,
        ordinal: block.ordinal,
      });
    }
  }

  return found;
}

export function artifactsLabel(count: number): string {
  return `Artifacts, ${count} ${count === 1 ? "item" : "items"}`;
}
