import type { Block } from "../../contract/run/block-contract.ts";
import { wording } from "./activity-wording.ts";

type Tool = Extract<Block, { kind: "tool" }>;

function withMore(label: string, others: number): string {
  return others > 0 ? `${label} and ${others} more` : label;
}

/* running tools in ordinal order; newest is the label */
export function activityLabel(running: readonly Tool[], newest: Block | null): string {
  const latest = running.at(-1);

  if (latest) {
    return withMore(wording(latest), running.length - 1);
  }

  if (newest?.kind === "reasoning") {
    return wording(newest);
  }

  return newest?.kind === "assistant_text" ? "Writing the reply" : "Working";
}
