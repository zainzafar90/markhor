import { injectRecognizer } from "../dictation/offer/dictation-injected.ts";
import { enablePaintLatency, markReceived } from "../perf/paint-latency.ts";
import { createMockApi, type MockApi } from "./mock-api.ts";
import { seedAgentChildDemo, seedPageDemo, seedShowSuggestDemo } from "./mock-demo-agent-tools.ts";
import { pinConnections, quietBackground, seedDeckDemoVps } from "./mock-demo-deck.ts";
import { seedBackgroundDemo } from "./background/mock-demo-background.ts";
import { seedStepRowsDemo } from "./step/mock-demo-steps.ts";
import { seedWorktreeDemo } from "./mock-demo-worktrees.ts";
import { seedScheduleDemo } from "./mock-demo-schedule.ts";
import { seedAttachmentDemo } from "./mock-demo-attachments.ts";
import { seedLightboxDemo } from "./lightbox/mock-demo-lightbox.ts";
import { createDemoMac } from "./mock-demo-mac.ts";
import { seedDemoMarks } from "./mock-demo-marks.ts";
import { RICH_TURNS } from "./mock-demo-rich.ts";
import { fillerTurns, seedConversation, type SeedTool } from "./mock-seed.ts";
import { mockRecognizer } from "./mock-dictation.ts";
import { installMockSpeech } from "./mock-speech-install.ts";
import { seedVpsProjects, seedVpsWorkspaceChats } from "./mock-demo-workspace.ts";
import { backdateChat } from "./workspace/mock-workspace-seed.ts";

const PERF_MESSAGE_COUNT = 50_000;

const SOURCE_TOOLS: readonly SeedTool[] = [
  { name: "Glob", input: '{"pattern":"src/*.ts"}', output: "src/app.ts\nsrc/queue.ts" },
  { name: "Read", input: '{"file_path":"src/app.ts"}', output: "export function app() {}" },
  { name: "Read", input: '{"file_path":"src/queue.ts"}', output: "export function drain() {}" },
  {
    name: "Bash",
    input: '{"command":"wc -l src/*.ts"}',
    output:
      "  12 src/app.ts\n  48 src/queue.ts\nsrc/queue.ts:12:5 warning: unused import (see src/app.ts#L7-L9)",
  },
];

type DemoOptions = {
  perf: boolean;
  empty: boolean;
  projects: number;
  stepMs?: number;
  latencyMs?: number;
};

export function createDemoEnvironments(options: DemoOptions): {
  vps: MockApi;
  mac: MockApi | null;
} {
  const vps = createDemoMockApi(options);

  injectRecognizer(mockRecognizer());
  installMockSpeech();

  if (options.empty || options.perf) {
    return { vps, mac: null };
  }

  const mac = createDemoMac(vps);

  return { vps, mac };
}

export function createDemoMockApi(options: DemoOptions): MockApi {
  const api = createMockApi({
    stepDelayMs: options.stepMs ?? 50,
    latencyMs: options.latencyMs ?? 40,
    harnesses: ["claude", "codex", "opencode", "acp"],
    acpAgents: [
      { id: "hermes", label: "Hermes" },
      { id: "grok", label: "Grok" },
      { id: "devin", label: "Devin" },
    ],
  });

  if (options.empty) {
    return api;
  }

  if (options.perf) {
    seedConversation(api, "50,000 messages", fillerTurns(PERF_MESSAGE_COUNT / 2));
    return probeStream(api);
  }

  const projects = seedVpsProjects(api, options.projects);
  const markhor = { projectId: projects.markhor, mode: "in_folder" as const };

  backdateChat(
    api,
    seedConversation(api, "Cold open query plan", fillerTurns(2), null, markhor),
    12,
  );
  backdateChat(api, seedConversation(api, "Tailscale HTTPS flag", fillerTurns(3), "codex"), 5);
  seedConversation(api, "Paging long transcripts", fillerTurns(60));
  const flaky = seedConversation(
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
    markhor,
  );
  seedAgentChildDemo(api, flaky, markhor);
  seedShowSuggestDemo(api, markhor);
  seedPageDemo(api, markhor);
  seedStepRowsDemo(api, markhor);
  seedBackgroundDemo(api, markhor);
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
      reasoning: "Find the sources, then read the two that matter.",
      tools: SOURCE_TOOLS,
      reply: [
        "Three files:",
        "",
        "1. `src/app.ts`, the shell",
        "2. `src/queue.ts:12`, the drain rules",
        "3. `src/transcript.ts`, the view",
        "",
        "```ts",
        'export const SOURCES = ["app", "queue", "transcript"] as const;',
        "```",
      ].join("\n"),
    },
  ]);
  seedVpsWorkspaceChats(api, projects);
  seedAttachmentDemo(api);
  seedLightboxDemo(api);
  seedDemoMarks(api);
  seedConversation(api, "Rich replies", [...RICH_TURNS], null, markhor);
  seedScheduleDemo(api, projects);
  seedDeckDemoVps(api, projects);
  seedWorktreeDemo(api, projects);
  quietBackground(api);
  pinConnections(api);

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
