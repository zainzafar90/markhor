import { enablePaintLatency, markReceived } from "../perf/paint-latency.ts";
import { createMockApi, type MockApi } from "./mock-api.ts";
import { fillerTurns, seedConversation } from "./mock-seed.ts";

export const PERF_MESSAGE_COUNT = 50_000;

export function createDemoMockApi(perf: boolean): MockApi {
  const api = createMockApi({
    stepDelayMs: 50,
    latencyMs: 40,
    harnesses: ["claude", "codex", "opencode"],
  });

  if (perf) {
    seedConversation(api, "50,000 messages", fillerTurns(PERF_MESSAGE_COUNT / 2));
    return probeStream(api);
  }

  seedConversation(api, "Paging long transcripts", fillerTurns(60));
  seedConversation(
    api,
    "Flaky queue test",
    [
      {
        prompt: "Why is the queue test flaky?",
        tool: true,
        reply: "The flaky test was a race in the queue drain: two runs could start at once.",
      },
    ],
    "codex",
  );
  seedConversation(api, "Queue drain rules", [
    {
      prompt: "When does the queue pause?",
      reasoning: "The contract says any non-completed end pauses the queue.",
      reply:
        "Any run that ends **without completing** pauses the queue:\n\n" +
        "| End | Queue |\n| --- | --- |\n| `failed` | paused |\n| `interrupted` | paused |\n" +
        "| `dispatch_unknown` | paused |\n\nNothing runs again until you press *Resume*, so a " +
        "crash never turns into a silent retry.",
    },
    {
      prompt: "List the source files",
      tool: true,
      reply: [
        "Three files:",
        "",
        "1. `src/app.ts`, the shell",
        "2. `src/queue.ts`, the drain rules",
        "3. `src/transcript.ts`, the view",
        "",
        "```ts",
        'export const SOURCES = ["app", "queue", "transcript"] as const;',
        "```",
      ].join("\n"),
    },
  ]);

  return api;
}

/* stamps text deltas on client receipt */
function probeStream(api: MockApi): MockApi {
  const streamEvents = api.streamEvents;

  enablePaintLatency();
  api.streamEvents = (after, handlers) =>
    streamEvents(after, {
      ...handlers,
      onEvent: (event) => {
        if (event.type === "run.text") {
          markReceived(event.data.block_id);
        }

        handlers.onEvent(event);
      },
    });

  return api;
}
