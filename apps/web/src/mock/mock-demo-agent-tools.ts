import type { MockApi } from "./mock-api.ts";
import { seedConversation } from "./mock-seed.ts";

type Placement = { projectId: string; mode: "in_folder" };

/* a chat an agent started, shown under its parent */
export function seedAgentChildDemo(api: MockApi, parentId: string, placement: Placement): string {
  const childId = seedConversation(
    api,
    "Check the retry backoff",
    [
      {
        prompt: "Read src/queue.ts and tell me if the retry backoff can overflow.",
        reply: "No. The backoff is capped at 30 seconds before it is doubled, so it stays bounded.",
      },
    ],
    null,
    placement,
  );
  const child = api.server.journal.conversations.get(childId);

  if (!child) {
    throw new Error("mock seed: agent child chat was not created");
  }

  child.startedBy = parentId;

  return childId;
}
