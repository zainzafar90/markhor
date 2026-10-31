import { useQueryClient, type QueryClient } from "@tanstack/react-query";
import { useCallback } from "react";

import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import { accessDraftPort } from "../file-editor/file-editor-draft-idb.ts";
import { archivedKey, conversationsKey, envRootKey } from "../environments/env-query-keys.ts";
import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import { forgetServerData, type ForgetResult } from "../environments/forget-server-data.ts";
import { accessSnapshotPort } from "../sync/snapshot-idb.ts";

export type RemoveOutcome =
  | { kind: "kept"; reason: string }
  | { kind: "forgotten" }
  | { kind: "partial"; reason: string; retry(): Promise<ForgetResult> };

function knownChats(queryClient: QueryClient, envKey: string): string[] {
  return [conversationsKey(envKey), archivedKey(envKey)].flatMap(
    (queryKey) =>
      queryClient
        .getQueryData<ConversationSummary[]>(queryKey)
        ?.map((chat) => chat.conversation_id) ?? [],
  );
}

/* unpair first: a failed save touches nothing */
export function useRemoveServer(): (url: string) => Promise<RemoveOutcome> {
  const environments = useEnvironments();
  const queryClient = useQueryClient();
  const { unpair } = environments.pairing;

  return useCallback(
    async (url) => {
      const session = sessionFor(environments, url);
      const chats = knownChats(queryClient, url);
      const saved = unpair(url);

      if (saved.kind === "failed") {
        return { kind: "kept", reason: saved.reason };
      }

      const closing = session?.close();

      await queryClient.cancelQueries({ queryKey: envRootKey(url) });
      queryClient.removeQueries({ queryKey: envRootKey(url) });
      await closing;

      const forget = async (): Promise<ForgetResult> =>
        forgetServerData(url, {
          storage: window.localStorage,
          snapshots: await accessSnapshotPort(),
          drafts: await accessDraftPort(),
          chats,
        });
      const result = await forget();

      return result.kind === "forgotten"
        ? result
        : { kind: "partial", reason: result.reason, retry: forget };
    },
    [environments, queryClient, unpair],
  );
}
