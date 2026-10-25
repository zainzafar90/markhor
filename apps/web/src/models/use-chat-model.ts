import { useQueryClient } from "@tanstack/react-query";
import { useMemo, useSyncExternalStore } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { conversationsKey } from "../environments/env-query-keys.ts";
import { DEFAULT_MODEL } from "./model-choices.ts";
import { sendModel, shownModel, type ModelChange } from "./model-change.ts";
import { modelSaver } from "./model-saver.ts";

export type ChatModel = {
  shown: string;
  change: ModelChange;
  send: string | null;
  choose(model: string): void;
};

/* saved: the list's value, null until loaded */
export function useChatModel(conversationId: string, saved: string | null): ChatModel {
  const session = useAppSession();
  const client = useQueryClient();
  const envKey = session.environment.key;
  const saver = useMemo(
    () =>
      modelSaver({
        client,
        listKey: conversationsKey(envKey),
        conversationId,
        save: (model) =>
          session.api.changeSettings(conversationId, { subagents: null, default_model: model }),
        onFailure(result) {
          if (result.kind === "rejected" && result.status === 401) {
            session.reportUnauthorized();
          }

          console.error("zenro: chat model change failed", { conversationId, kind: result.kind });
        },
      }),
    [client, session, envKey, conversationId],
  );
  const change = useSyncExternalStore(saver.subscribe, saver.change);
  const known = saved ?? DEFAULT_MODEL;

  return {
    shown: shownModel(known, change),
    change,
    send: sendModel(saved, change),
    choose: (model) => saver.choose(model, known),
  };
}
