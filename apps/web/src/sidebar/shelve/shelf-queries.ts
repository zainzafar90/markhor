import { apiValue } from "../../api/api-value.ts";
import type { AppSession } from "../../app/app-session.ts";
import type { ShelfReply } from "../../contract/cache/shelf-contract.ts";
import { shelfKey } from "../../environments/env-query-keys.ts";
import { readLocalShelf, writeLocalShelf } from "./shelve-settings.ts";
import { shelfMigration } from "./shelve-sync.ts";

async function settle(session: AppSession, reply: ShelfReply): Promise<ShelfReply> {
  const local = readLocalShelf();

  switch (shelfMigration(reply, local)) {
    case "adopt_server": {
      writeLocalShelf({ after: reply.after, keepOpenPrs: reply.keep_open_prs });

      return reply;
    }
    case "push_local": {
      return apiValue(
        session,
        session.api.setShelf({ after: local.after, keep_open_prs: local.keepOpenPrs }),
      );
    }
    case "nothing": {
      return reply;
    }
  }
}

export function shelfQuery(session: AppSession) {
  return {
    queryKey: shelfKey(session.environment.key),
    queryFn: async (): Promise<ShelfReply> =>
      settle(session, await apiValue(session, session.api.getShelf())),
  };
}
