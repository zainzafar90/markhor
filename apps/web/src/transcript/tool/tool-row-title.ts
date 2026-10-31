import type { Block } from "../../contract/run/block-contract.ts";
import { toolLabel } from "../activity/activity-tool-label.ts";

type Tool = Extract<Block, { kind: "tool" }>;

/* tense follows call state; raw input in body */
export function toolRowTitle(tool: Tool): string {
  return toolLabel(tool, tool.is_error === null ? "live" : "done");
}
