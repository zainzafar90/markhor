import { reasoningBlockId, textBlockId } from "../contract/run/block-ids.ts";
import type { EventBody } from "../contract/run/event-contract.ts";
import type { EndReason } from "../contract/run/run-end-contract.ts";
import type { MockJournal } from "./mock-journal.ts";
import { liveSteps, type LiveStep } from "./tool/mock-live-script.ts";
import { todoSteps } from "./mock-todo-script.ts";
import { toolKindSteps } from "./tool/mock-tool-script.ts";
import { workSteps } from "./mock-work-script.ts";

export type RunEnd = "completed" | "failed" | "interrupted" | "unknown";

const PREVIEW_LIMIT = 4_096;

const USAGE_LIMIT_FLAG = "/usage-limit";

export const AWAIT_APPROVAL = "await_approval";

export const AWAIT_QUESTION = "await_question";

export type MockStep = EventBody | LiveStep | typeof AWAIT_APPROVAL | typeof AWAIT_QUESTION;

const REPLY = [
  "## Streaming plan",
  "",
  "The mock agent streams **Markdown** in small chunks, the way the server merges deltas every",
  "50 ms. Only the active block re-parses; older blocks stay put.",
  "",
  "- Parse in a worker with `mdast-util-from-markdown`",
  "- Highlight code with `lowlight`",
  "  - a small language subset keeps the bundle lean",
  "- [x] plain text first",
  "- [ ] swap in the tree without moving the scroll",
  "",
  "| Stage | Thread | Budget | Cache key | Notes |",
  "| :--- | :---: | ---: | :--- | :--- |",
  "| Parse | worker | 50 ms | `contentHash(text)` | newest text wins |",
  "| Render | main | 16 ms | `blockId` | older blocks never re-render |",
  "",
  "```ts",
  "export function throttle(slot: Slot, now: number): boolean {",
  "  /* newest text wins */",
  '  return now - slot.sentAt >= 50 && slot.queued !== "";',
  "}",
  "```",
  "",
  "```rust",
  "fn merge(deltas: &[&str]) -> String {",
  "    deltas.iter().copied().collect()",
  "}",
  "```",
  "",
  "> Nothing here talks to a real model. See [the spec](https://example.com/markhor) for more.",
].join("\n");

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
        facts: { kind: "read", target: "src/app.ts", added: null, removed: null },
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

const PLAN = [
  "# Move the cache behind one module",
  "",
  "1. Add `cache-store.ts` with get, set and clear",
  "2. Point the three callers at it",
  "3. Delete the old copies",
  "4. Run the web tests",
].join("\n");

function planToolStep(): EventBody {
  return {
    type: "run.tool_call",
    data: {
      tool_id: "plan1",
      name: "ExitPlanMode",
      input_preview: JSON.stringify({ plan: PLAN }),
      input_blob_id: null,
    },
  };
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

  if (text.includes("/plan-approve")) {
    return [reasoning, planToolStep(), AWAIT_APPROVAL];
  }

  if (text.includes("/question")) {
    return [reasoning, AWAIT_QUESTION];
  }

  const body = text.includes("/long")
    ? Array.from({ length: 12 }, () => REPLY).join("\n\n")
    : REPLY;
  const reply = `You said: “${text.trim()}”.\n\n${body}`;
  const textSteps = chunks(reply, 24).map((chunk) => textStep(runId, chunk));
  const tools = [
    ...(text.includes("/tool") ? toolSteps(journal, runId) : []),
    ...(text.includes("/work") ? workSteps(runId) : []),
    ...toolKindSteps(text),
    ...liveSteps(text),
  ];
  const [first, middle, last] = todoSteps(text);
  const half = Math.floor(textSteps.length / 2);

  return [
    reasoning,
    ...first,
    ...tools,
    ...textSteps.slice(0, half),
    ...middle,
    ...textSteps.slice(half),
    ...last,
  ];
}

export function endingFor(text: string): RunEnd {
  if (text.includes("/unknown")) {
    return "unknown";
  }

  return text.includes("/fail") || text.includes(USAGE_LIMIT_FLAG) ? "failed" : "completed";
}

/* resume offer needs the usage_limit reason */
export function endReasonFor(text: string): { reason?: EndReason } {
  return text.includes(USAGE_LIMIT_FLAG) ? { reason: "usage_limit" } : {};
}
