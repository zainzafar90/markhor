import { useQuery, useQueryClient, type QueryClient } from "@tanstack/react-query";

import { failureMessage } from "../api/zenro-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import type { ZenroEvent } from "../contract/event-contract.ts";
import type { TodoItem, TodoListReply } from "../contract/todo-contract.ts";
import { todosKey } from "../environments/env-query-keys.ts";
import { newerTodos } from "./todo-model.ts";

const NONE: readonly TodoItem[] = [];

/* the server derives it; events keep it fresh */
export function useTodoList(conversationId: string): readonly TodoItem[] {
  const session = useAppSession();
  const client = useQueryClient();
  const key = todosKey(session.environment.key, conversationId);
  const query = useQuery({
    queryKey: key,
    queryFn: async (): Promise<TodoListReply> => {
      const result = await session.api.getTodos(conversationId);

      if (result.kind !== "ok") {
        throw new Error(failureMessage(result, session.reportUnauthorized));
      }

      return newerTodos(client.getQueryData<TodoListReply>(key), result.value);
    },
    staleTime: Number.POSITIVE_INFINITY,
  });

  return query.data?.items ?? NONE;
}

/* newest seq wins; older snapshots are dropped */
export function applyTodoEvent(
  client: QueryClient,
  envKey: string,
  event: Extract<ZenroEvent, { type: "run.todos" }>,
): void {
  const conversationId = event.conversation_id;

  if (conversationId === null) {
    return;
  }

  client.setQueryData<TodoListReply>(todosKey(envKey, conversationId), (old) => {
    if (old !== undefined && old.seq >= event.seq) {
      return old;
    }

    return {
      environment_id: event.environment_id,
      conversation_id: conversationId,
      seq: event.seq,
      items: event.data.items,
    };
  });
}
