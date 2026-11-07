import type { Block } from "../contract/run/block-contract.ts";
import { isPlanToolName } from "./plan-card-model.ts";
import { turnsPlanOff } from "./plan-implement-model.ts";

export type PlanOffSource = {
  awaitingIds(): readonly string[];
  get(blockId: string): Block | undefined;
};

/* plan off when a watched approval allows */
export function createPlanOffWatch(source: PlanOffSource, planOff: () => void): { check(): void } {
  const watched = new Set<string>();

  return {
    check() {
      for (const id of source.awaitingIds()) {
        const block = source.get(id);

        if (block?.kind === "approval" && isPlanToolName(block.tool_name)) {
          watched.add(id);
        }
      }

      for (const id of watched) {
        const block = source.get(id);

        if (block?.kind !== "approval" || block.status === "pending") {
          continue;
        }

        watched.delete(id);

        if (turnsPlanOff("pending", block.status)) {
          planOff();
        }
      }
    },
  };
}
