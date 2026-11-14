import { isPlanBlock } from "../plans/plan-card-model.ts";
import { SHOW_FILE_TOOL } from "./show-tool-output.ts";

type Named = { kind: string; name?: string } | undefined;

export function isShowFileBlock(block: Named): boolean {
  return block?.kind === "tool" && block.name === SHOW_FILE_TOOL;
}

/* these cards stand alone, survive folds */
export function isCardBlock(block: Named): boolean {
  return isPlanBlock(block) || isShowFileBlock(block);
}
