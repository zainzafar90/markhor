import { useQueryClient } from "@tanstack/react-query";
import { useCallback, useRef } from "react";

import type { TransferState, TransferView } from "../contract/transfer/transfer-contract.ts";
import { archivedKey, conversationsKey } from "../environments/env-query-keys.ts";

/* the chat lists change when a move locks, settles or fails */
export function useMoveRefresh(envKeys: readonly string[]): (view: TransferView) => void {
  const queryClient = useQueryClient();
  const seen = useRef<TransferState | null>(null);

  return useCallback(
    (view: TransferView) => {
      if (seen.current === view.state) {
        return;
      }

      seen.current = view.state;

      for (const envKey of envKeys) {
        void queryClient.invalidateQueries({ queryKey: conversationsKey(envKey) });
        void queryClient.invalidateQueries({ queryKey: archivedKey(envKey) });
      }
    },
    [queryClient, envKeys],
  );
}
