import { enablePaintLatency, markReceived } from "../perf/paint-latency.ts";
import { createMockApi, type MockApi } from "./mock-api.ts";
import { fillerTurns, seedConversation } from "./mock-seed.ts";

export const PERF_MESSAGE_COUNT = 50_000;

const DAY_MS = 24 * 60 * 60 * 1000;

/* backdates a seed so the sidebar shows ages */
function lastActive(api: MockApi, conversationId: string, daysAgo: number): void {
  const conversation = api.server.journal.conversations.get(conversationId);

  if (!conversation) {
    throw new Error("mock seed: conversation to backdate is missing");
  }

  conversation.lastActivityAt = new Date(Date.now() - daysAgo * DAY_MS).toISOString();
}

export function createDemoMockApi(options: { perf: boolean; empty: boolean }): MockApi {
  const api = createMockApi({
    stepDelayMs: 50,
    latencyMs: 40,
    harnesses: ["claude", "codex", "opencode"],
  });

  if (options.empty) {
    return api;
  }

  if (options.perf) {
    seedConversation(api, "50,000 messages", fillerTurns(PERF_MESSAGE_COUNT / 2));
    return probeStream(api);
  }

  lastActive(api, seedConversation(api, "Cold open query plan", fillerTurns(2)), 12);
  lastActive(api, seedConversation(api, "Tailscale HTTPS flag", fillerTurns(3), "codex"), 5);
  lastActive(api, seedConversation(api, "Encrypted backups to R2", fillerTurns(4)), 1.2);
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
