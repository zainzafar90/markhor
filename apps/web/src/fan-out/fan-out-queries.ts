import { useMemo } from "react";
import { useQueries, type UseQueryOptions } from "@tanstack/react-query";

import { failureMessage } from "../api/zenro-api.ts";
import type { AppSession } from "../app/app-session.ts";
import type { ChatGroupView } from "../contract/chat-group-contract.ts";
import { chatGroupsKey } from "../environments/env-query-keys.ts";
import { useEnvironments } from "../environments/environments-context.tsx";
import type { GroupsByEnv } from "./fan-out-sidebar-items.ts";

export function chatGroupsQuery(session: AppSession): UseQueryOptions<ChatGroupView[]> {
  return {
    queryKey: chatGroupsKey(session.environment.key),
    queryFn: async (): Promise<ChatGroupView[]> => {
      const result = await session.api.listChatGroups();

      if (result.kind !== "ok") {
        throw new Error(failureMessage(result, session.reportUnauthorized));
      }

      return result.value.groups;
    },
  };
}

function dataOf(results: { data: ChatGroupView[] | undefined }[]): (ChatGroupView[] | undefined)[] {
  return results.map((result) => result.data);
}

/* a server whose groups fail to load shows its chats plain */
export function useChatGroups(): GroupsByEnv {
  const { sessions } = useEnvironments();
  const lists = useQueries({ queries: sessions.map(chatGroupsQuery), combine: dataOf });

  return useMemo(
    () =>
      new Map(
        sessions.flatMap((session, index): [string, ChatGroupView[]][] => {
          const list = lists[index];

          return list === undefined ? [] : [[session.environment.key, list]];
        }),
      ),
    [sessions, lists],
  );
}
