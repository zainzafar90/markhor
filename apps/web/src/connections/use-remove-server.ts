import { useQueryClient } from "@tanstack/react-query";
import { useCallback } from "react";

import { envRootKey } from "../environments/env-query-keys.ts";
import { useEnvironments } from "../environments/environments-context.tsx";
import { forgetServerData, type ForgetResult } from "../environments/forget-server-data.ts";
import { openSnapshotPort } from "../sync/snapshot-idb.ts";

/* forgets the pairing, then what this device kept for it */
export function useRemoveServer(): (url: string) => Promise<ForgetResult> {
  const { pairing } = useEnvironments();
  const queryClient = useQueryClient();
  const { unpair } = pairing;

  return useCallback(
    async (url) => {
      unpair(url);
      /* the session must dispose before its keys go */
      await new Promise<void>((resolve) => window.setTimeout(resolve, 0));
      await queryClient.cancelQueries({ queryKey: envRootKey(url) });
      queryClient.removeQueries({ queryKey: envRootKey(url) });

      return forgetServerData(url, {
        storage: window.localStorage,
        snapshots: await openSnapshotPort(),
      });
    },
    [queryClient, unpair],
  );
}
