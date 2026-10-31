import { skipToken, useQuery } from "@tanstack/react-query";
import { useCallback } from "react";

import type { PreviewTransferRequest } from "../contract/transfer/transfer-contract.ts";
import type { TransferPreview } from "../contract/transfer/transfer-preview-contract.ts";
import type { TransferApi } from "./transfer-api.ts";
import { failureText } from "./transfer-start-outcome.ts";

export type PreviewState =
  | { kind: "idle" }
  | { kind: "loading" }
  | { kind: "ready"; preview: TransferPreview }
  | { kind: "failed"; message: string };

/* a dry run on every open, and again on demand; it changes nothing */
export function useMovePreview(
  hub: TransferApi,
  request: PreviewTransferRequest | null,
): { state: PreviewState; reload(): void } {
  /* not under "env": move events must not re-run the dry run */
  const query = useQuery({
    queryKey: ["transfer-preview", request],
    gcTime: 0,
    staleTime: 0,
    retry: false,
    queryFn:
      request === null
        ? skipToken
        : async (): Promise<TransferPreview> => {
            const result = await hub.previewMove(request);

            if (result.kind !== "ok") {
              throw new Error(failureText(result));
            }

            return result.value;
          },
  });
  const { refetch } = query;
  const reload = useCallback((): void => void refetch(), [refetch]);

  if (request === null) {
    return { state: { kind: "idle" }, reload };
  }

  if (query.isFetching) {
    return { state: { kind: "loading" }, reload };
  }

  if (query.isError) {
    return { state: { kind: "failed", message: query.error.message }, reload };
  }

  return {
    state: query.data === undefined ? { kind: "loading" } : { kind: "ready", preview: query.data },
    reload,
  };
}
