import type { Block } from "../contract/run/block-contract.ts";
import { isPlanBlock } from "../plans/plan-card-model.ts";
import { createEnumSetting } from "./feel-enum-setting.ts";

export const TOOL_DISPLAYS = ["all", "hide-successful", "hide-all"] as const;

export type ToolDisplay = (typeof TOOL_DISPLAYS)[number];

export const toolDisplaySetting = createEnumSetting("markhor.tool-display", TOOL_DISPLAYS, "all");

type Lookup = { get(blockId: string): Block | undefined };

/* plans and failures always show; running calls hide only in hide-all */
function hidden(block: Block | undefined, mode: ToolDisplay): boolean {
  if (block?.kind !== "tool" || isPlanBlock(block) || block.is_error === true) {
    return false;
  }

  return mode === "hide-all" || block.is_error === false;
}

/* same array back when nothing hides */
export function visibleOrder(
  order: readonly string[],
  lookup: Lookup,
  mode: ToolDisplay,
): readonly string[] {
  if (mode === "all") {
    return order;
  }

  return order.filter((id) => !hidden(lookup.get(id), mode));
}

export function sameIds(one: readonly string[], two: readonly string[]): boolean {
  return one.length === two.length && one.every((id, index) => id === two[index]);
}
