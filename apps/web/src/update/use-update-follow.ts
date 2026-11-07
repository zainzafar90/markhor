import { useQueryClient } from "@tanstack/react-query";
import { useEffect, useRef } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { UpdateStatus } from "../contract/workspace/update-contract.ts";
import { isInstalling } from "./update-notice-model.ts";
import { updateKey } from "./update-queries.ts";

/* a restart may come from another device */
function useRefetchOnReconnect(sessions: readonly AppSession[]): void {
  const client = useQueryClient();

  useEffect(() => {
    const stops = sessions.map((session) => {
      let last = session.sync.snapshot().connection;

      return session.sync.subscribe(() => {
        const next = session.sync.snapshot().connection;

        if (next === "connected" && last !== "connected") {
          void client.invalidateQueries({ queryKey: updateKey(session.environment.key) });
        }

        last = next;
      });
    });

    return () => stops.forEach((stop) => stop());
  }, [client, sessions]);
}

/* this page's server moved: load its UI */
export function useUpdateFollow(
  sessions: readonly AppSession[],
  statuses: readonly (UpdateStatus | undefined)[],
): void {
  const loadedOn = useRef<string | null | undefined>(undefined);
  const at = sessions.findIndex((session) => session.environment.current);
  const status = statuses[at];

  useRefetchOnReconnect(sessions);

  useEffect(() => {
    if (status === undefined) {
      return;
    }

    loadedOn.current ??= status.current;

    if (!isInstalling(status) && loadedOn.current !== status.current) {
      window.location.reload();
    }
  }, [status]);
}
