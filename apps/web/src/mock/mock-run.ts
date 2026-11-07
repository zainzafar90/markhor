import { uuidV7 } from "../api/uuid-v7.ts";
import { COMPACT_COMMAND } from "../contract/conversation/context-contract.ts";
import { expireMockApprovals, requestMockApproval } from "./mock-approval.ts";
import { mockCompactSteps, mockContextStep } from "./mock-context.ts";
import { emit, type MockCommand, type MockConversation, type MockJournal } from "./mock-journal.ts";
import { isLiveStep } from "./tool/mock-live-script.ts";
import { mockRunModel } from "./mock-models.ts";
import { askMockQuestion, expireMockQuestions } from "./mock-question.ts";
import { answeredText, questionsFor } from "./mock-question-script.ts";
import { crashSteps, recoverMockRun, recoveryFor } from "./mock-recovery.ts";
import { steerSteps } from "./mock-steer.ts";
import {
  AWAIT_APPROVAL,
  AWAIT_QUESTION,
  endingFor,
  endReasonFor,
  scriptFor,
  textStep,
  type MockStep,
  type RunEnd,
} from "./mock-run-script.ts";

function stepsFor(journal: MockJournal, chat: string, text: string, runId: string): MockStep[] {
  const recovery = recoveryFor(text);

  if (recovery) {
    return crashSteps(runId, recovery);
  }

  if (text.trim() === COMPACT_COMMAND) {
    return mockCompactSteps(journal, chat, runId);
  }

  return endingFor(text) === "unknown" ? [] : scriptFor(journal, text, runId);
}

export function startMockRun(
  journal: MockJournal,
  conversation: MockConversation,
  command: MockCommand,
  stepDelayMs: number,
  onEnd: (end: RunEnd | "recovered") => void,
): void {
  const runId = uuidV7();
  const ids = { runId, commandId: command.receipt.command_id };
  const ending = endingFor(command.text);
  const recovery = recoveryFor(command.text);
  const steps = stepsFor(journal, conversation.id, command.text, runId);
  const startsRun = ending !== "unknown" && recovery !== "not_started";
  let timer: ReturnType<typeof setTimeout> | null = null;
  let awaiting = false;
  let index = -1;
  let parts = 0;

  function finish(end: RunEnd, error: string | null): void {
    conversation.activeRun = null;
    expireMockApprovals(journal, conversation, ids);
    expireMockQuestions(journal, conversation, ids);
    command.status = end === "unknown" ? "dispatch_unknown" : end;

    if (end === "unknown") {
      emit(journal, conversation, ids, {
        type: "run.dispatch_unknown",
        data: { reason: "mock adapter exited before confirming the turn" },
      });
    } else {
      emit(journal, conversation, ids, {
        type: "run.usage",
        data: {
          scope: "self_only",
          completeness: "complete",
          run: {
            uncached_input_tokens: 200,
            cache_read_tokens: 1000,
            cache_write_tokens: null,
            cache_write_5m_tokens: null,
            cache_write_1h_tokens: null,
            output_tokens: 180,
            reported_cost_usd: null,
          },
          session: null,
          models: [],
        },
      });

      if (command.text.trim() !== COMPACT_COMMAND) {
        emit(journal, conversation, ids, mockContextStep(journal, conversation.id));
      }

      emit(journal, conversation, ids, {
        type: "run.ended",
        data: { status: end, error, ...endReasonFor(command.text) },
      });
    }

    onEnd(end);
  }

  /* simulates a crash, then boot recovery */
  function crash(outcome: NonNullable<typeof recovery>): void {
    conversation.activeRun = null;
    expireMockApprovals(journal, conversation, ids);
    expireMockQuestions(journal, conversation, ids);
    recoverMockRun(journal, conversation, command, ids, outcome);
    onEnd("recovered");
  }

  function resume(reply: string): void {
    awaiting = false;
    steps.push(textStep(runId, reply));
    timer = setTimeout(step, stepDelayMs);
  }

  /* the hang variant ends the run while pending */
  function awaitUser(kind: typeof AWAIT_APPROVAL | typeof AWAIT_QUESTION): void {
    const hang = /\/(approve|question)-hang/.test(command.text);
    const reply = (text: string): void => {
      if (!hang) {
        resume(text);
      }
    };

    awaiting = !hang;

    if (kind === AWAIT_APPROVAL) {
      requestMockApproval(
        journal,
        conversation,
        ids,
        (decision) => reply(decision !== "deny" ? "Done." : "Okay, skipped."),
        command.text,
      );
    } else {
      askMockQuestion(journal, conversation, ids, questionsFor(command.text), (body) =>
        reply(answeredText(body)),
      );
    }

    if (hang) {
      timer = setTimeout(step, stepDelayMs);
    }
  }

  function step(): void {
    timer = null;

    if (index === -1 && startsRun) {
      command.status = "running";
      emit(journal, conversation, ids, {
        type: "run.started",
        data: {
          native_session_id: uuidV7(),
          model: mockRunModel(conversation.harness, command.receipt.settings_snapshot.model),
        },
      });
    }

    index += 1;

    const next = steps[index];

    if (next === AWAIT_APPROVAL || next === AWAIT_QUESTION) {
      awaitUser(next);
      return;
    }

    if (isLiveStep(next)) {
      const frame = { run_id: runId, ...next.live };

      journal.live.forEach((listener) => listener(frame));
      timer = setTimeout(step, next.waitMs);
      return;
    }

    if (next) {
      emit(journal, conversation, ids, next);
      timer = setTimeout(step, stepDelayMs);
      return;
    }

    if (recovery) {
      crash(recovery);
      return;
    }

    finish(ending, ending === "failed" ? "mock agent failed on purpose" : null);
  }

  command.status = "dispatching";
  command.runId = runId;
  conversation.activeRun = {
    runId,
    startedAt: new Date().toISOString(),
    commandId: ids.commandId,
    steer: (text) => steerSteps(steps, index + 1, runId, text, (parts += 1)),
    stop: () => {
      if (timer !== null || awaiting) {
        clearTimeout(timer ?? undefined);
        timer = null;
        awaiting = false;
        finish("interrupted", null);
      }
    },
  };
  timer = setTimeout(step, stepDelayMs);
}
