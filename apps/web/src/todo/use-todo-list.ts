import { useQuery, useQueryClient, type QueryClient } from "@tanstack/react-query";

import { apiValue } from "../api/api-value.ts";
import { useAppSession } from "../app/app-context.tsx";
import type { MarkhorEvent } from "../contract/run/event-contract.ts";
import type { TodoItem, TodoListReply } from "../contract/run/todo-contract.ts";
import { todosKey } from "../environments/env-query-keys.ts";
import { newerTodos, todoFailed } from "./todo-model.ts";

const NONE: readonly TodoItem[] = [];

export type TodoLoad = {
  items: readonly TodoItem[];
  explanation: string | null;
  failed: boolean;
  retry(): void;
};

/* the server derives it; events keep it fresh */
/* false: chat page still loading */
export function useTodoLoad(conversationId: string, settled = true): TodoLoad {
  const session = useAppSession();
  const client = useQueryClient();
  const key = todosKey(session.environment.key, conversationId);
  const query = useQuery({
    queryKey: key,
    queryFn: async (): Promise<TodoListReply> => {
      const reply = await apiValue(session, session.api.getTodos(conversationId));

      return newerTodos(client.getQueryData<TodoListReply>(key), reply);
    },
    staleTime: Number.POSITIVE_INFINITY,
    enabled: settled,
  });

  return {
    items: query.data?.items ?? NONE,
    explanation: query.data?.explanation ?? null,
    failed: todoFailed(query),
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
      explanation: event.data.explanation,
    };
  });
}
