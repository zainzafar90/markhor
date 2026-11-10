import type { Block } from "../contract/run/block-contract.ts";
import { isPlanBlock } from "../plans/plan-card-model.ts";
import { createEnumSetting } from "./feel-enum-setting.ts";

export const TOOL_DISPLAYS = ["all", "hide-successful", "hide-all", "zen"] as const;

export type ToolDisplay = (typeof TOOL_DISPLAYS)[number];

export const toolDisplaySetting = createEnumSetting("markhor.tool-display", TOOL_DISPLAYS, "all");

type Lookup = { get(blockId: string): Block | undefined };

function hidden(block: Block | undefined, mode: ToolDisplay): boolean {
  if (block?.kind !== "tool" || isPlanBlock(block) || block.is_error === true) {
    return false;
  }

  return mode === "hide-all" || mode === "zen" || block.is_error === false;
}

/* zen: last reply per run */
function lastReplies(order: readonly string[], lookup: Lookup): Set<string> {
  const last = new Map<string, string>();

  for (const id of order) {
    const block = lookup.get(id);

    if (block?.kind === "assistant_text") {
      last.set(block.run_id ?? id, id);
    }
  }

  return new Set(last.values());
}

function zenHidden(block: Block | undefined, id: string, replies: Set<string>): boolean {
  return block?.kind === "reasoning" || (block?.kind === "assistant_text" && !replies.has(id));
}

/* same array back when nothing hides */
export function visibleOrder(
  order: readonly string[],
  lookup: Lookup,
  mode: ToolDisplay,
  /* the block Find is showing stays */
  keep: string | null = null,
): readonly string[] {
  if (mode === "all") {
    return order;
  }

  const replies = mode === "zen" ? lastReplies(order, lookup) : new Set<string>();

  return order.filter(
    (id) =>
      id === keep ||
      !(hidden(lookup.get(id), mode) || (mode === "zen" && zenHidden(lookup.get(id), id, replies))),
  );
}

export function sameIds(one: readonly string[], two: readonly string[]): boolean {
  return one.length === two.length && one.every((id, index) => id === two[index]);
}
