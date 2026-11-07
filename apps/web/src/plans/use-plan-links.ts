import { useSyncExternalStore } from "react";

import type { Block } from "../contract/run/block-contract.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { isPlanToolName } from "./plan-card-model.ts";
import { approvalForPlan, isNewestPlan, planToolFor } from "./plan-link.ts";

type ToolBlock = Extract<Block, { kind: "tool" }>;
type ApprovalBlock = Extract<Block, { kind: "approval" }>;

/* the approval this plan call raised, if any */
export function usePlanApproval(store: TranscriptStore, tool: ToolBlock): ApprovalBlock | null {
  return useSyncExternalStore(store.blocks.subscribeAny, () =>
    approvalForPlan(store.blocks.from(tool.ordinal), tool),
  );
}

export function useIsNewestPlan(store: TranscriptStore, tool: ToolBlock): boolean {
  return useSyncExternalStore(store.blocks.subscribeAny, () =>
    isNewestPlan(store.blocks.from(tool.ordinal), tool),
  );
}

export function usePlanToolFor(store: TranscriptStore, approval: ApprovalBlock): ToolBlock | null {
  const isPlan = isPlanToolName(approval.tool_name);

  return useSyncExternalStore(store.blocks.subscribeAny, () =>
    isPlan ? planToolFor(store.blocks.from(0), approval) : null,
  );
}
