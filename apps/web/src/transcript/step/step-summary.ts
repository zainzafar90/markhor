import type { Block } from "../../contract/run/block-contract.ts";
import type { ToolKind } from "../../contract/run/tool-facts-contract.ts";
import { rowLabelOf, rowKind } from "../tool/tool-row-label.ts";
import { summarizeTools } from "../tool/tool-summary.ts";
import { parkedKind, parkedStepOf } from "./parked-step.ts";

export type StepIcon = ToolKind | "thought" | "mixed";

export type StepSummary = {
  text: string;
  failed: boolean;
  icon: StepIcon;
  /* newest step, shown while working */
  current: string;
};

type Member = Block | undefined;

function iconOf(block: Member): StepIcon | null {
  const parked = parkedStepOf(block);

  if (parked !== null) {
    return parkedKind(parked.name);
  }

  if (block?.kind === "tool") {
    return rowKind(block);
  }

  return block?.kind === "reasoning" ? "thought" : null;
}

/* one kind keeps its icon */
function groupIcon(members: readonly Member[]): StepIcon {
  const kinds = new Set(members.map(iconOf).filter((kind) => kind !== null));
  const [only] = kinds;

  return kinds.size === 1 && only !== undefined ? only : "mixed";
}

function wordsOf(block: Member): string {
  const parked = parkedStepOf(block);

  if (parked !== null) {
    return parked.detail === null ? parked.name : `${parked.name}: ${parked.detail}`;
  }

  if (block?.kind === "tool") {
    const label = rowLabelOf(block, block.is_error === null);

    return [label.verb, label.target].filter((part) => part !== null).join(" ");
  }

  return block?.kind === "reasoning" ? "Thinking" : "";
}

export function summarizeSteps(members: readonly Member[]): StepSummary {
  return {
    text: summarizeTools(members),
    failed: members.some((block) => block?.kind === "tool" && block.is_error === true),
    icon: groupIcon(members),
    current: wordsOf(members.at(-1)),
  };
}
