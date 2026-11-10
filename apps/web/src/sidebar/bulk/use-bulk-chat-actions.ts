import { useQueryClient } from "@tanstack/react-query";
import { useMemo } from "react";

import { archiveNow } from "../../archive/archive-now.ts";
import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { chatRowKey } from "../../conversations/sidebar-items.ts";
import { useChatMarks } from "../../conversations/use-chat-marks.ts";
import { sessionFor, useEnvironments } from "../../environments/environments-context.tsx";
import { chatSelection } from "./chat-selection.ts";

export type BulkActions = {
  pin(rows: readonly ChatRow[], pinned: boolean): Promise<number>;
  /* resolves with how many failed; those stay selected */
  archive(rows: readonly ChatRow[]): Promise<number>;
};

const keyOf = (row: ChatRow): string => chatRowKey(row.envKey, row.id);

function failedCount(results: readonly boolean[]): number {
  return results.filter((done) => !done).length;
}

export function useBulkChatActions(): BulkActions {
  const environments = useEnvironments();
  const marker = useChatMarks();
  const queryClient = useQueryClient();

  return useMemo(
    () => ({
      async pin(rows, pinned) {
        const results = await Promise.all(
          rows.map((row) => marker(row.envKey, row.id, { mark: "pin", pinned })),
        );

        return failedCount(results);
      },
      async archive(rows) {
        const results = await Promise.all(
          rows.map(async (row) => {
            const session = sessionFor(environments, row.envKey);
            const done = session ? await archiveNow(session, queryClient, row.id) : false;

            if (done) {
              chatSelection.drop([keyOf(row)]);
            }

            return done;
          }),
        );

        return failedCount(results);
      },
    }),
    [environments, marker, queryClient],
  );
}
