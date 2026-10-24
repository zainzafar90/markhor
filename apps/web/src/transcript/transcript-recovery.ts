import type { Block } from "../contract/block-contract.ts";
import type { ZenroEvent } from "../contract/event-contract.ts";
import type { Reconciled } from "../contract/reconcile-contract.ts";

export type RunRecovery = Reconciled & { runId: string | null };

type Listener = () => void;

/* what boot recovery found, per user command */
export type RecoveryIndex = {
  forCommand(commandId: string): RunRecovery | undefined;
  isRecovered(blockId: string): boolean;
  apply(event: ZenroEvent, changed: readonly Block[]): void;
  subscribe(listener: Listener): () => void;
};

export function createRecoveryIndex(): RecoveryIndex {
  const byCommand = new Map<string, RunRecovery>();
  const completedRuns = new Set<string>();
  const recovered = new Set<string>();
  const listeners = new Set<Listener>();

  function remember(event: Extract<ZenroEvent, { type: "run.reconciled" }>): void {
    if (event.command_id !== null) {
      byCommand.set(event.command_id, { runId: event.run_id, ...event.data });
    }

    if (event.data.outcome === "completed" && event.run_id !== null) {
      completedRuns.add(event.run_id);
    }
  }

  /* text after a completed reconcile came from history */
  function isRecoveredText(event: ZenroEvent): boolean {
    return event.type === "run.text" && event.run_id !== null && completedRuns.has(event.run_id);
  }

  return {
    forCommand: (commandId) => byCommand.get(commandId),
    isRecovered: (blockId) => recovered.has(blockId),
    apply(event, changed) {
      if (event.type === "run.reconciled") {
        remember(event);
      } else if (isRecoveredText(event)) {
        changed.forEach((block) => recovered.add(block.block_id));
      } else {
        return;
      }

      listeners.forEach((listener) => listener());
    },
    subscribe(listener) {
      listeners.add(listener);

      return () => listeners.delete(listener);
    },
  };
}
