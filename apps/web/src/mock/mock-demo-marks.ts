import type { MockApi } from "./mock-api.ts";
import { markMockConversation } from "./mock-marks.ts";

/* seeds skip events, so unread comes from live runs */
export function seedDemoMarks(api: MockApi): void {
  const { journal } = api.server;
  const chats = api.server.listConversations().conversations;
  const [, , pinned] = chats;
  const snoozed = chats.at(-1);

  if (pinned) {
    markMockConversation(journal, pinned.conversation_id, { mark: "pin", pinned: true });
  }

  if (snoozed && snoozed !== pinned) {
    markMockConversation(journal, snoozed.conversation_id, { mark: "snooze", until: null });
  }
}
