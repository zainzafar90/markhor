import type { Block } from "../../contract/block-contract.ts";

/* index into the prompts; shown detects an edit */
export type HistoryCursor = { index: number; shown: string };

export type HistoryStep =
  | { kind: "show"; cursor: HistoryCursor }
  | { kind: "clear" }
  | { kind: "stay" };

/* oldest first; a repeat in a row counts once */
export function sentPrompts(blocks: Iterable<Block>): string[] {
  const prompts: string[] = [];

  for (const block of blocks) {
    if (block.kind !== "user_text" || block.text.trim() === "") {
      continue;
    }

    if (prompts.at(-1) !== block.text) {
      prompts.push(block.text);
    }
  }

  return prompts;
}

function show(prompts: readonly string[], index: number): HistoryStep {
  const text = prompts[index];

  return text === undefined ? { kind: "stay" } : { kind: "show", cursor: { index, shown: text } };
}

export function stepBack(prompts: readonly string[], cursor: HistoryCursor | null): HistoryStep {
  if (cursor === null) {
    return show(prompts, prompts.length - 1);
  }

  return cursor.index === 0 ? { kind: "stay" } : show(prompts, cursor.index - 1);
}

/* past the newest clears the box */
export function stepForward(prompts: readonly string[], cursor: HistoryCursor | null): HistoryStep {
  if (cursor === null) {
    return { kind: "stay" };
  }

  return cursor.index + 1 >= prompts.length ? { kind: "clear" } : show(prompts, cursor.index + 1);
}

/* any edit leaves history mode */
export function stillRecalled(cursor: HistoryCursor | null, text: string): HistoryCursor | null {
  return cursor !== null && cursor.shown === text ? cursor : null;
}
