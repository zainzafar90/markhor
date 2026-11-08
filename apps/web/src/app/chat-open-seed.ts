import type { QueryClient } from "@tanstack/react-query";

import type { BlockPage } from "../contract/run/block-contract.ts";
import type { TodoListReply } from "../contract/run/todo-contract.ts";
import type { ImportStatusReply } from "../contract/transfer/session-import-contract.ts";
import { importStatusKey, todosKey } from "../environments/env-query-keys.ts";
import { newerTodos } from "../todo/todo-model.ts";

export function seedChatOpen(
  client: QueryClient,
  envKey: string,
  conversationId: string,
  page: BlockPage,
): void {
  const { todos } = page;

  /* todos marks the page; older servers send neither */
  if (todos === undefined) {
    return;
  }

  const listKey = todosKey(envKey, conversationId);

  client.setQueryData<TodoListReply>(listKey, (current) => newerTodos(current, todos));
  client.setQueryData<ImportStatusReply>(importStatusKey(envKey, conversationId), {
    environment_id: page.environment_id,
    conversation_id: conversationId,
    import: page.import ?? null,
  });
}
