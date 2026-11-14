import type { BlockIndex } from "../store/transcript-blocks.ts";
import type { Block } from "../../contract/run/block-contract.ts";
import { summarizeSteps, type StepSummary } from "../step/step-summary.ts";

type SummarySource<T> = {
  subscribe(listener: () => void): () => void;
  snapshot(): T;
};

type Blocks = Pick<BlockIndex, "get" | "subscribeBlock">;

/* recomputes only when a member changes */
export function memberSource<T>(
  blocks: Blocks,
  members: readonly string[],
  derive: (members: readonly (Block | undefined)[]) => T,
): SummarySource<T> {
  let value: T | null = null;

  return {
    subscribe(listener) {
      const changed = (): void => {
        value = null;
        listener();
      };
      const stops = members.map((id) => blocks.subscribeBlock(id, changed));

      value = null;
      return () => stops.forEach((stop) => stop());
    },
    snapshot() {
      value ??= derive(members.map((id) => blocks.get(id)));
      return value;
    },
  };
}

export function summarySource(
  blocks: Blocks,
  members: readonly string[],
): SummarySource<StepSummary> {
  return memberSource(blocks, members, summarizeSteps);
}
