import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useRef } from "react";

import { useAppSession } from "../../app/app-context.tsx";
import type { ConversationSummary } from "../../contract/conversation/conversation-contract.ts";
import { useChatMarks } from "../../conversations/use-chat-marks.ts";
import { shelfQuery } from "./shelf-queries.ts";
import { setShelfWriter, shelfWriter } from "./shelf-write.ts";
import { forgetLocalKept, readLocalKept } from "./shelve-local-kept.ts";
import { keptMigration } from "./shelve-sync.ts";

type EnvChats = { key: string; chats: readonly ConversationSummary[] | null };

export function useShelfSync(envs: readonly EnvChats[]): void {
  const session = useAppSession();
  const client = useQueryClient();
  const mark = useChatMarks();
  const migrating = useRef(false);

  useQuery(shelfQuery(session));

  useEffect(() => {
    setShelfWriter(shelfWriter(session, client));

    return () => setShelfWriter(null);
  }, [session, client]);

  useEffect(() => {
    const kept = readLocalKept();

    if (kept.size === 0 || migrating.current) {
      return;
    }

    const rows = envs.flatMap((env) =>
      (env.chats ?? []).map((chat) => ({
        envKey: env.key,
        id: chat.conversation_id,
        keep: chat.marks.keep_on_deck === true,
      })),
    );
    const { push, handled } = keptMigration(kept, rows);

    if (handled.length === 0) {
      return;
    }

    migrating.current = true;
    void Promise.all(
      push.map((chat) => mark(chat.envKey, chat.id, { mark: "keep_on_deck", keep_on_deck: true })),
    )
      .then((saved) => {
        if (saved.every(Boolean) && !forgetLocalKept(handled)) {
          console.warn("markhor: old keep marks not cleared");
        }
      })
      .finally(() => {
        migrating.current = false;
      });
  }, [envs, mark]);
}
