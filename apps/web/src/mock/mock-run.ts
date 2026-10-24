import { uuidV7 } from "../api/uuid-v7.ts";
import { emit, type MockCommand, type MockConversation, type MockJournal } from "./mock-journal.ts";
import { endingFor, scriptFor, type RunEnd } from "./mock-run-script.ts";

export function startMockRun(
  journal: MockJournal,
  conversation: MockConversation,
  command: MockCommand,
  stepDelayMs: number,
  onEnd: (end: RunEnd) => void,
): void {
  const runId = uuidV7();
  const ids = { runId, commandId: command.receipt.command_id };
  const ending = endingFor(command.text);
  const steps = ending === "unknown" ? [] : scriptFor(journal, command.text, runId);
  let timer: ReturnType<typeof setTimeout> | null = null;
  let index = -1;

  function finish(end: RunEnd, error: string | null): void {
    conversation.activeRun = null;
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
          input_tokens: 1200,
          output_tokens: 180,
          cache_read_tokens: 1000,
          cache_write_tokens: null,
        },
      });
      emit(journal, conversation, ids, { type: "run.ended", data: { status: end, error } });
    }

    onEnd(end);
  }

  function step(): void {
    timer = null;

    if (index === -1 && ending !== "unknown") {
      command.status = "running";
      emit(journal, conversation, ids, {
        type: "run.started",
        data: { native_session_id: uuidV7(), model: "mock-sonnet" },
      });
    }

    index += 1;

    const next = steps[index];

    if (next) {
      emit(journal, conversation, ids, next);
      timer = setTimeout(step, stepDelayMs);
      return;
    }

    finish(ending, ending === "failed" ? "mock agent failed on purpose" : null);
  }

  command.status = "dispatching";
  command.runId = runId;
  conversation.activeRun = {
    runId,
    commandId: ids.commandId,
    stop: () => {
      if (timer !== null) {
        clearTimeout(timer);
        timer = null;
        finish("interrupted", null);
      }
    },
  };
  timer = setTimeout(step, stepDelayMs);
}
