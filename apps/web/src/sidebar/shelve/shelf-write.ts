import type { QueryClient } from "@tanstack/react-query";

import { apiValue } from "../../api/api-value.ts";
import type { AppSession } from "../../app/app-session.ts";
import { shelfKey } from "../../environments/env-query-keys.ts";
import { readLocalShelf, sameShelf, writeLocalShelf, type ShelfValue } from "./shelve-settings.ts";

/* null: saved; else the reason it was not */
type ShelfWriter = (next: ShelfValue) => Promise<string | null>;

let writer: ShelfWriter | null = null;

export function setShelfWriter(next: ShelfWriter | null): void {
  writer = next;
}

export function changeShelf(change: Partial<ShelfValue>): Promise<string | null> {
  if (writer === null) {
    return Promise.resolve("No server is connected to save this.");
  }

  return writer({ ...readLocalShelf(), ...change });
}

/* a refusal restores the old value */
export function shelfWriter(session: AppSession, client: QueryClient): ShelfWriter {
  return async (next) => {
    const before = readLocalShelf();

    writeLocalShelf(next);

    try {
      const reply = await apiValue(
        session,
        session.api.setShelf({ after: next.after, keep_open_prs: next.keepOpenPrs }),
      );

      writeLocalShelf({ after: reply.after, keepOpenPrs: reply.keep_open_prs });
      client.setQueryData(shelfKey(session.environment.key), reply);

      return null;
    } catch (error) {
      if (sameShelf(readLocalShelf(), next)) {
        writeLocalShelf(before);
      }

      return error instanceof Error ? error.message : String(error);
    }
  };
}
