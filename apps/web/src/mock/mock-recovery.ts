import { recoveredTextBlockId } from "../contract/run/block-ids.ts";
import type { CommandStatus } from "../contract/run/command-contract.ts";
import type { EventBody } from "../contract/run/event-contract.ts";
import type { ReconcileOutcome } from "../contract/conversation/reconcile-contract.ts";
import { emit, type MockCommand, type MockConversation, type MockJournal } from "./mock-journal.ts";
import { textStep } from "./mock-run-script.ts";

type RunIds = { runId: string; commandId: string };

export const RECOVERED_PAUSE_REASON = "recovered after restart";

export const NEVER_REACHED_ERROR = "never reached the agent (checked its history)";

const TRIGGERS: ReadonlyArray<[string, ReconcileOutcome]> = [
  ["/recover-not-started", "not_started"],
  ["/recover-completed", "completed"],
  ["/recover-interrupted", "interrupted"],
  ["/recover-unknown", "unknown"],
];

const EVIDENCE: Record<ReconcileOutcome, string> = {
  not_started: "the prompt is not in Claude's session history",
  completed: "the prompt and a finished reply are in Claude's session history",
  interrupted: "the prompt is in Claude's session history without a finished reply",
  unknown: "this agent can't be checked yet",
};

export const RECOVERED_TEXT =
  "Done. The queue drain now takes a lock, so two runs can never start at once.";

export function recoveryFor(text: string): ReconcileOutcome | null {
  return TRIGGERS.find(([trigger]) => text.includes(trigger))?.[1] ?? null;
}

/* what streamed before the simulated crash */
export function crashSteps(runId: string, outcome: ReconcileOutcome): EventBody[] {
  return outcome === "not_started" ? [] : [textStep(runId, "Looking at the queue drain…")];
}

function applied(
  runId: string,
  outcome: ReconcileOutcome,
): { status: CommandStatus; events: EventBody[] } {
  switch (outcome) {
    case "not_started": {
      return {
        status: "failed",
        events: [{ type: "run.ended", data: { status: "failed", error: NEVER_REACHED_ERROR } }],
      };
    }
    case "completed": {
      const recovered: EventBody = {
        type: "run.text",
        data: { block_id: recoveredTextBlockId(runId), text: RECOVERED_TEXT },
      };

      return {
        status: "completed",
        events: [recovered, { type: "run.ended", data: { status: "completed", error: null } }],
      };
    }
    case "interrupted": {
      return {
        status: "interrupted",
        events: [{ type: "run.ended", data: { status: "interrupted", error: null } }],
      };
    }
    case "unknown": {
      return { status: "dispatch_unknown", events: [] };
    }
  }
}

/* boot order: dispatch_unknown, reconciled, then its effects */
export function recoverMockRun(
  journal: MockJournal,
  conversation: MockConversation,
  command: MockCommand,
  ids: RunIds,
  outcome: ReconcileOutcome,
): void {
  const result = applied(ids.runId, outcome);

  command.status = result.status;
  emit(journal, conversation, ids, {
    type: "run.dispatch_unknown",
    data: { reason: "Markhor restarted before the run finished" },
  });
  emit(journal, conversation, ids, {
    type: "run.reconciled",
    data: { outcome, evidence: EVIDENCE[outcome] },
  });
  result.events.forEach((body) => emit(journal, conversation, ids, body));
}
