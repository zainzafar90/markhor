import type { QueryClient } from "@tanstack/react-query";

import type { BackgroundTasksUpdate } from "../contract/background/background-tasks-contract.ts";
import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import { conversationsKey } from "../environments/env-query-keys.ts";
import { applyUpdate, leavesAwake, listsWakeup } from "./background-tasks-state.ts";

export function applyBackgroundTasks(
  client: QueryClient,
  envKey: string,
  update: BackgroundTasksUpdate,
): void {
  const key = conversationsKey(envKey);
  const chat = client
    .getQueryData<ConversationSummary[]>(key)
    ?.find((item) => item.conversation_id === update.conversation_id);

  client.setQueryData<readonly ConversationSummary[]>(key, (chats) =>
    chats === undefined ? chats : applyUpdate(chats, update),
  );

  if (chat !== undefined && (leavesAwake(chat, update) || listsWakeup(update))) {
    void client.invalidateQueries({ queryKey: key });
  }
}
