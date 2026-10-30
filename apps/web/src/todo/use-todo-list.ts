import { useQuery, useQueryClient, type QueryClient } from "@tanstack/react-query";

import { failureMessage } from "../api/markhor-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import type { MarkhorEvent } from "../contract/event-contract.ts";
import type { TodoItem, TodoListReply } from "../contract/todo-contract.ts";
import { todosKey } from "../environments/env-query-keys.ts";
import { newerTodos } from "./todo-model.ts";

const NONE: readonly TodoItem[] = [];

export type TodoLoad = { items: readonly TodoItem[]; failed: boolean; retry(): void };

/* the server derives it; events keep it fresh */
export function useTodoLoad(conversationId: string): TodoLoad {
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

  return {
    items: query.data?.items ?? NONE,
    failed: query.isError && query.data === undefined,
    retry: () => void query.refetch(),
  };
}

export function useTodoList(conversationId: string): readonly TodoItem[] {
  return useTodoLoad(conversationId).items;
}

/* newest seq wins; older snapshots are dropped */
export function applyTodoEvent(
  client: QueryClient,
  envKey: string,
  event: Extract<MarkhorEvent, { type: "run.todos" }>,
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
