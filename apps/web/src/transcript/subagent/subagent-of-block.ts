import type { Block } from "../../contract/run/block-contract.ts";
import { toolFactsOf } from "../../contract/run/tool-facts-contract.ts";
import type { SubagentFacts } from "../../contract/subagent/subagent-facts-contract.ts";

export function subagentOfBlock(block: Block | undefined): SubagentFacts | undefined {
  return block?.kind === "tool" ? toolFactsOf(block).subagent : undefined;
}
