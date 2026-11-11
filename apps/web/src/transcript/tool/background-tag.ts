import type { Block } from "../../contract/run/block-contract.ts";
import { toolFactsOf } from "../../contract/run/tool-facts-contract.ts";

export type BackgroundTag = "Running" | "Stopped";

type Tool = Extract<Block, { kind: "tool" }>;

const TASK_ID = /\bID:\s*([\w-]{1,64})/;

/* Claude names the task in the start result */
export function taskIdOf(output: string | null): string | null {
  return TASK_ID.exec(output ?? "")?.[1] ?? null;
}

function stopsTask(block: Block, runId: string | null, id: string): boolean {
  return block.kind === "tool" && block.run_id === runId && toolFactsOf(block).stops === id;
}

/* null: not a background task; later: blocks after this one */
export function backgroundTag(
  tool: Tool,
  later: readonly Block[],
  runLive: boolean,
): BackgroundTag | null {
  if (toolFactsOf(tool).background !== true || tool.is_error === true) {
    return null;
  }

  const id = taskIdOf(tool.output_preview);
  const stopped = id !== null && later.some((block) => stopsTask(block, tool.run_id, id));

  return runLive && !stopped ? "Running" : "Stopped";
}
