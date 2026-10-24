import { reasoningBlockId, textBlockId } from "../contract/block-contract.ts";
import type { EventBody } from "../contract/event-contract.ts";
import type { MockJournal } from "./mock-journal.ts";

export type RunEnd = "completed" | "failed" | "interrupted" | "unknown";

const PREVIEW_LIMIT = 4_096;

export const AWAIT_APPROVAL = "await_approval";

export type MockStep = EventBody | typeof AWAIT_APPROVAL;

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

export function textStep(runId: string, text: string): EventBody {
  return { type: "run.text", data: { block_id: textBlockId(runId, 0), text } };
}

export function scriptFor(journal: MockJournal, text: string, runId: string): MockStep[] {
  const reasoning: EventBody = {
    type: "run.reasoning",
    data: {
      block_id: reasoningBlockId(runId, 0),
      text: "Reading the request and planning a short reply.",
    },
  };

  if (text.includes("/approve")) {
    return [reasoning, AWAIT_APPROVAL];
  }

  const body = text.includes("/long")
    ? Array.from({ length: 12 }, () => REPLY).join("\n\n")
    : REPLY;
  const reply = `You said: “${text.trim()}”.\n\n${body}`;
  const textSteps = chunks(reply, 24).map((chunk) => textStep(runId, chunk));
  const tools = text.includes("/tool") ? toolSteps(journal, runId) : [];

  return [reasoning, ...tools, ...textSteps];
}

export function endingFor(text: string): RunEnd {
  if (text.includes("/unknown")) {
    return "unknown";
  }

  return text.includes("/fail") ? "failed" : "completed";
}
