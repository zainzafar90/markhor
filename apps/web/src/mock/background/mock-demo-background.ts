import type { BackgroundTask } from "../../contract/conversation/background-tasks-contract.ts";
import type { MockApi } from "../mock-api.ts";
import type { MockConversation } from "../mock-journal.ts";
import { seedConversation } from "../mock-seed.ts";
import { setMockBackground } from "./mock-background.ts";

type Placement = { projectId: string; mode: "in_folder" };

const DEV_SERVER: BackgroundTask = { id: "b1x2y3z4a", kind: "command", description: "pnpm dev" };

const RESEARCH: BackgroundTask = {
  id: "a5k9m2q7r",
  kind: "agent",
  description: "Research the catalog",
};

/* a second task arrives while the chat is open */
const LIVE_DELAY_MS = 8_000;

function chatOf(api: MockApi, id: string): MockConversation {
  const chat = api.server.journal.conversations.get(id);

  if (!chat) {
    throw new Error("mock seed: background chat was not created");
  }

  return chat;
}

/* one idle chat with two tasks; one awake chat with one */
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

  if (typeof window !== "undefined") {
    setTimeout(
      () => setMockBackground(journal, chatOf(api, awake), [DEV_SERVER, RESEARCH], true),
      LIVE_DELAY_MS,
    );
  }
}
