import type { BackgroundTask } from "../../contract/background/background-tasks-contract.ts";
import type { MockApi } from "../mock-api.ts";
import type { MockConversation } from "../mock-journal.ts";
import { seedConversation } from "../mock-seed.ts";
import { WAKEUP_TASK_ID } from "../../background/background-tasks-state.ts";
import { setMockBackground } from "./mock-background.ts";

type Placement = { projectId: string; mode: "in_folder" };

const DEV_SERVER: BackgroundTask = { id: "b1x2y3z4a", kind: "command", description: "pnpm dev" };

const RESEARCH: BackgroundTask = {
  id: "a5k9m2q7r",
  kind: "agent",
  description: "Research the catalog",
};

const WAKEUP: BackgroundTask = {
  id: WAKEUP_TASK_ID,
  kind: "command",
  description: "Scheduled wake-up",
};

const LIVE_DELAY_MS = 8_000;
const MINUTE = 60_000;

function chatOf(api: MockApi, id: string): MockConversation {
  const chat = api.server.journal.conversations.get(id);

  if (!chat) {
    throw new Error("mock seed: background chat was not created");
  }

  return chat;
}

export function seedBackgroundDemo(api: MockApi, placement: Placement): void {
  const { journal } = api.server;
  const idle = seedConversation(
    api,
    "Serve the docs",
    [{ prompt: "Start the docs server", reply: "The docs server runs on port 4000." }],
    "claude",
    placement,
  );
  const awake = seedConversation(
    api,
    "Review the catalog",
    [{ prompt: "Look over the catalog", reply: "Reading the catalog files now." }],
    "claude",
    placement,
  );

  setMockBackground(journal, chatOf(api, idle), [DEV_SERVER, RESEARCH], false);
  setMockBackground(journal, chatOf(api, awake), [DEV_SERVER], true);

  const waiting = seedConversation(
    api,
    "Watch the deploy",
    [{ prompt: "Check the deploy in an hour", reply: "I will look again in 12 minutes." }],
    "claude",
    placement,
  );
  const cold = seedConversation(
    api,
    "Refactor the importer",
    [{ prompt: "Split the importer", reply: "The importer is now three small modules." }],
    "claude",
    placement,
  );

  setMockBackground(journal, chatOf(api, waiting), [WAKEUP], false, Date.now() + 12 * MINUTE);
  chatOf(api, cold).cache = {
    last_model_at: new Date(Date.now() - 125 * MINUTE).toISOString(),
    context_tokens: 120_000,
  };

  if (typeof window !== "undefined") {
    setTimeout(
      () => setMockBackground(journal, chatOf(api, awake), [DEV_SERVER, RESEARCH], true),
      LIVE_DELAY_MS,
    );
  }
}
