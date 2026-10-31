import { useMemo } from "react";
import { useQueries, type UseQueryOptions } from "@tanstack/react-query";

import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import type { ChatGroupView } from "../contract/conversation/chat-group-contract.ts";
import { chatGroupsKey } from "../environments/env-query-keys.ts";
import { useEnvironments } from "../environments/environments-context.tsx";
import type { GroupsByEnv } from "./chat-group-sidebar-items.ts";

export function chatGroupsQuery(session: AppSession): UseQueryOptions<ChatGroupView[]> {
  return {
    queryKey: chatGroupsKey(session.environment.key),
    queryFn: async (): Promise<ChatGroupView[]> => {
      return (await apiValue(session, session.api.listChatGroups())).groups;
    },
  };
}

function dataOf(results: { data: ChatGroupView[] | undefined }[]): (ChatGroupView[] | undefined)[] {
  return results.map((result) => result.data);
}

/* failed groups load shows chats plain */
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
