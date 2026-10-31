import type { QueryClient } from "@tanstack/react-query";

import type { ApiResult } from "../api/markhor-api.ts";
import type { ChatSettingsReply } from "../contract/conversation/chat-settings-contract.ts";
import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";

export type SaveFailure = Exclude<ApiResult<ChatSettingsReply>, { kind: "ok" }>;

/* each field saves on its own queue */
export type SettingField = "default_model" | "permission_mode" | "plan" | "effort";

export type SaverDeps = {
  client: QueryClient;
  listKey: readonly unknown[];
  conversationId: string;
  field: SettingField;
  save(value: string, expectedRevision: number): Promise<ApiResult<ChatSettingsReply>>;
  onFailure(result: SaveFailure): void;
};

export type Observed = { model: string; revision: number };

export function observed(deps: SaverDeps): Observed | null {
  const chat = deps.client
    .getQueryData<ConversationSummary[]>(deps.listKey)
    ?.find((each) => each.conversation_id === deps.conversationId);

  return chat === undefined ? null : { model: chat[deps.field], revision: chat.settings_revision };
}

/* a reply never replaces a newer observation */
export function apply(deps: SaverDeps, reply: ChatSettingsReply): void {
  deps.client.setQueryData<ConversationSummary[]>(deps.listKey, (chats) =>
    chats?.map((chat) =>
      chat.conversation_id === reply.conversation_id &&
      chat.settings_revision < reply.settings_revision
        ? {
            ...chat,
            default_model: reply.default_model,
            permission_mode: reply.permission_mode,
            plan: reply.plan,
            effort: reply.effort,
            settings_revision: reply.settings_revision,
          }
        : chat,
    ),
  );
  /* also cancels list reads older than the write */
  void deps.client.invalidateQueries({ queryKey: deps.listKey, exact: true });
}

/* true only once a fresh list read landed */
export async function reread(deps: SaverDeps): Promise<boolean> {
  const before = deps.client.getQueryState(deps.listKey)?.dataUpdateCount ?? 0;

  await deps.client.refetchQueries({ queryKey: deps.listKey, exact: true });

  const after = deps.client.getQueryState(deps.listKey);

  return after?.status === "success" && after.dataUpdateCount > before;
}
