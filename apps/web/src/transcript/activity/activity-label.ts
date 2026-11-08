import type { Block } from "../../contract/run/block-contract.ts";
import { MAX_LABEL } from "./activity-text.ts";
import { wording } from "./activity-wording.ts";

type Tool = Extract<Block, { kind: "tool" }>;

/* suffix is kept whole; the label gives way */
function withMore(label: string, others: number): string {
  if (others <= 0) {
    return label;
  }

  const suffix = ` and ${others} more`;
  const room = MAX_LABEL - suffix.length;
  const head = label.length > room ? `${label.slice(0, Math.max(room - 1, 0))}…` : label;

  return `${head}${suffix}`;
}

/* running tools ordinal-ordered; newest is the label */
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
