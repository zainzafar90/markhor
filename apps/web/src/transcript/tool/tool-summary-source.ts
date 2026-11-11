import type { BlockIndex } from "../store/transcript-blocks.ts";
import type { Block } from "../../contract/run/block-contract.ts";
import { summarizeTools } from "./tool-summary.ts";

type SummarySource = {
  subscribe(listener: () => void): () => void;
  snapshot(): string;
};

type Blocks = Pick<BlockIndex, "get" | "subscribeBlock">;

/* recomputes only when a member changes */
export function memberSource(
  blocks: Blocks,
  members: readonly string[],
  derive: (members: readonly (Block | undefined)[]) => string,
): SummarySource {
  let value: string | null = null;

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

export function summarySource(blocks: Blocks, members: readonly string[]): SummarySource {
  return memberSource(blocks, members, summarizeTools);
}
