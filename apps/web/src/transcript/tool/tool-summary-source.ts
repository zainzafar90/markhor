import type { BlockIndex } from "../store/transcript-blocks.ts";
import { summarizeTools } from "./tool-summary.ts";

export type SummarySource = {
  subscribe(listener: () => void): () => void;
  snapshot(): string;
};

/* recounts only when a member changes */
export function summarySource(
  blocks: Pick<BlockIndex, "get" | "subscribeBlock">,
  members: readonly string[],
): SummarySource {
  let summary: string | null = null;

  return {
    subscribe(listener) {
      const changed = (): void => {
        summary = null;
        listener();
      };
      const stops = members.map((id) => blocks.subscribeBlock(id, changed));

      summary = null;
      return () => stops.forEach((stop) => stop());
    },
    snapshot() {
      summary ??= summarizeTools(members.map((id) => blocks.get(id)));
      return summary;
    },
  };
}
