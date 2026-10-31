import type { Block } from "../../contract/run/block-contract.ts";

/* newest block of a run of repeats: stable when older pages load */
export type SentPrompt = { id: string; text: string };

/* block id keeps its place when older prompts prepend; shown detects an edit */
export type HistoryCursor = { id: string; shown: string };

export type HistoryStep =
  | { kind: "show"; cursor: HistoryCursor }
  | { kind: "clear" }
  | { kind: "stay" };

/* oldest first; a repeat in a row counts once */
export function sentPrompts(blocks: Iterable<Block>): SentPrompt[] {
  const prompts: SentPrompt[] = [];

  for (const block of blocks) {
    if (block.kind !== "user_text" || block.text.trim() === "") {
      continue;
    }

    if (prompts.at(-1)?.text === block.text) {
      prompts[prompts.length - 1] = { id: block.block_id, text: block.text };
    } else {
      prompts.push({ id: block.block_id, text: block.text });
    }
  }

  return prompts;
}

function show(prompts: readonly SentPrompt[], index: number): HistoryStep {
  const prompt = prompts[index];

  return prompt === undefined
    ? { kind: "stay" }
    : { kind: "show", cursor: { id: prompt.id, shown: prompt.text } };
}

export function stepBack(
  prompts: readonly SentPrompt[],
  cursor: HistoryCursor | null,
): HistoryStep {
  const at = cursor === null ? -1 : prompts.findIndex((prompt) => prompt.id === cursor.id);

  if (at === -1) {
    return show(prompts, prompts.length - 1);
  }

  return at === 0 ? { kind: "stay" } : show(prompts, at - 1);
}

/* past the newest clears the box */
export function stepForward(
  prompts: readonly SentPrompt[],
  cursor: HistoryCursor | null,
): HistoryStep {
  const at = cursor === null ? -1 : prompts.findIndex((prompt) => prompt.id === cursor.id);

  if (at === -1) {
    return { kind: "stay" };
  }

  return at + 1 >= prompts.length ? { kind: "clear" } : show(prompts, at + 1);
}

/* one gate for keys and the phone button: a pending question blocks recall */
export function recallStep(
  prompts: readonly SentPrompt[],
  cursor: HistoryCursor | null,
  direction: "back" | "forward",
  awaitingAnswer: boolean,
): HistoryStep {
  if (awaitingAnswer) {
    return { kind: "stay" };
  }

  return direction === "back" ? stepBack(prompts, cursor) : stepForward(prompts, cursor);
}

/* any edit leaves history mode */
export function stillRecalled(cursor: HistoryCursor | null, text: string): HistoryCursor | null {
  return cursor !== null && cursor.shown === text ? cursor : null;
}
