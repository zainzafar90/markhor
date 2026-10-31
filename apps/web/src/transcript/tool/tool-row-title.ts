import type { Block } from "../../contract/run/block-contract.ts";
import { toolLabel } from "../activity/activity-tool-label.ts";

type Tool = Extract<Block, { kind: "tool" }>;

/* a sentence in the tense of the call; raw input stays in the body */
export function toolRowTitle(tool: Tool): string {
  return toolLabel(tool, tool.is_error === null ? "live" : "done");
}
