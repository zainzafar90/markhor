import { updateComposer } from "../../composer/composer-insert.ts";
import { applyBlock, type HandoffKind } from "./pr-handoff-block.ts";

export type StageResult = { kind: "staged" } | { kind: "failed"; message: string };

/* writes composer text only; never sends */
export function stageHandoff(
  conversationId: string,
  kind: HandoffKind,
  block: string,
): StageResult {
  try {
    updateComposer(conversationId, (text) => applyBlock(text, kind, block));

    return { kind: "staged" };
  } catch (failure) {
    console.error("markhor: could not stage a hand-off", failure);

    return {
      kind: "failed",
      message: "This browser could not save the draft. Nothing was staged.",
    };
  }
}
