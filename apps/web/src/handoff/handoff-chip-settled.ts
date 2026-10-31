import { useSyncExternalStore } from "react";

import type { Block } from "../contract/run/block-contract.ts";
import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import type { SwitchKind } from "../contract/transfer/handoff-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import type { ChipView } from "./handoff-chip-view.ts";

type Divider = Extract<Block, { kind: "agent_switch" }>;

export function newestDivider(
  order: readonly string[],
  get: (blockId: string) => Block | undefined,
): Divider | null {
  for (let index = order.length - 1; index >= 0; index -= 1) {
    const block = get(order[index] ?? "");

    if (block?.kind === "agent_switch" && block.rewound === undefined) {
      return block;
    }
  }

  return null;
}

export type PendingTarget = { harness: Harness; acp_agent?: string; kind: SwitchKind };

export function pendingTarget(summary: ConversationSummary | null): PendingTarget | null {
  const pending = summary?.pending_switch;

  if (summary === null || pending === undefined) {
    return null;
  }

  return {
    harness: summary.harness,
    ...(summary.acp_agent === undefined ? {} : { acp_agent: summary.acp_agent }),
    kind: pending.kind,
  };
}

export function dividerMatches(
  divider: Pick<Divider, "agent" | "acp_agent" | "switch_kind"> | null,
  target: PendingTarget | null,
): boolean {
  if (divider === null || target === null) {
    return false;
  }

  return (
    divider.agent === target.harness &&
    divider.acp_agent === target.acp_agent &&
    divider.switch_kind === target.kind
  );
}

export function useSwitchDivider(
  store: TranscriptStore,
  summary: ConversationSummary | null,
): boolean {
  const target = pendingTarget(summary);

  return useSyncExternalStore(store.blocks.subscribeAny, () =>
    dividerMatches(newestDivider(store.blocks.order(), store.blocks.get), target),
  );
}

/* refusals and failures stay visible */
export function settledChip(view: ChipView | null, dividerShown: boolean): ChipView | null {
  if (view === null || !dividerShown) {
    return view;
  }

  return view.kind === "refused" || view.kind === "failed" ? view : null;
}
