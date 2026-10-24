import { reasoningBlockId, textBlockId } from "../contract/block-contract.ts";
import type { EventBody } from "../contract/event-contract.ts";
import { uuidV7 } from "../api/uuid-v7.ts";
import { emit, type MockCommand, type MockConversation, type MockJournal } from "./mock-journal.ts";

export type RunEnd = "completed" | "failed" | "interrupted" | "unknown";

const PREVIEW_LIMIT = 4_096;

const REPLY =
  "Here is a calm, streamed answer from the mock agent. It arrives in small chunks, the way the " +
  "server merges deltas every 50 ms, so the transcript can show smooth typing without " +
  "re-rendering older blocks.\n\nNothing here talks to a real model; the mock follows the " +
  "contract so the UI can be exercised offline.";

function chunks(text: string, size: number): string[] {
  const result: string[] = [];

  for (let index = 0; index < text.length; index += size) {
    result.push(text.slice(index, index + size));
  }

  return result;
}

function toolSteps(journal: MockJournal, runId: string): EventBody[] {
  const output = Array.from(
    { length: 400 },
    (_, line) => `${line + 1}\tconst value${line} = ${line};`,
  ).join("\n");
  const blobId = `blob-${runId}`;

  journal.blobs.set(blobId, output);

  return [
    {
      type: "run.tool_call",
      data: {
        tool_id: "t1",
        name: "Read",
        input_preview: '{"file_path":"src/app.ts"}',
        input_blob_id: null,
      },
    },
    {
      type: "run.tool_result",
      data: {
        tool_id: "t1",
        is_error: false,
        output_preview: output.slice(0, PREVIEW_LIMIT),
        blob_id: blobId,
      },
    },
  ];
}

function scriptFor(journal: MockJournal, text: string, runId: string): EventBody[] {
  const reasoning: EventBody = {
    type: "run.reasoning",
    data: {
      block_id: reasoningBlockId(runId, 0),
      text: "Reading the request and planning a short reply.",
    },
  };
  const body = text.includes("/long")
    ? Array.from({ length: 12 }, () => REPLY).join("\n\n")
    : REPLY;
  const reply = `You said: “${text.trim()}”.\n\n${body}`;
  const textSteps = chunks(reply, 24).map((chunk): EventBody => ({
    type: "run.text",
    data: { block_id: textBlockId(runId, 0), text: chunk },
  }));
  const tools = text.includes("/tool") ? toolSteps(journal, runId) : [];

  return [reasoning, ...tools, ...textSteps];
}

function endingFor(text: string): RunEnd {
  if (text.includes("/unknown")) {
    return "unknown";
  }

  return text.includes("/fail") ? "failed" : "completed";
}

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
