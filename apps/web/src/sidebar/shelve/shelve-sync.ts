import type { ShelfReply } from "../../contract/cache/shelf-contract.ts";
import { SHELF_DEFAULT, sameShelf, type ShelfValue } from "./shelve-settings.ts";

export type ShelfMigration = "nothing" | "adopt_server" | "push_local";

/* defaults never overwrite the server */
export function shelfMigration(server: ShelfReply, local: ShelfValue): ShelfMigration {
  if (server.configured) {
    const theirs = { after: server.after, keepOpenPrs: server.keep_open_prs };

    return sameShelf(theirs, local) ? "nothing" : "adopt_server";
  }

  return sameShelf(local, SHELF_DEFAULT) ? "nothing" : "push_local";
}

type ChatRef = { envKey: string; id: string };

type KeptRow = ChatRef & { keep?: boolean };

export type KeptMigration = {
  /* known chats the server has not marked yet */
  push: ChatRef[];
  handled: string[];
};

export function keptKey(chat: ChatRef): string {
  return `${chat.envKey}:${chat.id}`;
}

export function keptMigration(kept: ReadonlySet<string>, rows: readonly KeptRow[]): KeptMigration {
  const known = rows.filter((row) => kept.has(keptKey(row)));

  return {
    push: known
      .filter((row) => row.keep !== true)
      .map((row) => ({ envKey: row.envKey, id: row.id })),
    handled: known.map(keptKey),
  };
}
