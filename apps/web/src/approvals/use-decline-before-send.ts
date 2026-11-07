import { useMemo, useSyncExternalStore } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { SendChoice } from "../steer/steer-gate.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { approvalsToDecline, declineApprovals, pendingApprovalIds } from "./approval-feedback.ts";

const sleep = (ms: number): Promise<void> => new Promise((resolve) => setTimeout(resolve, ms));

/* ids joined so the snapshot compares by value */
export function usePendingApprovals(store: TranscriptStore): string[] {
  const key = useSyncExternalStore(store.blocks.subscribeAny, () =>
    pendingApprovalIds(store.blocks.from(0)).join(","),
  );

  return useMemo(() => (key === "" ? [] : key.split(",")), [key]);
}

/* queued sends decline waiting approvals first */
export function useDeclineBeforeSend(store: TranscriptStore): {
  run(choice: SendChoice, send: () => void, fail: (message: string) => void): void;
} {
  const { api } = useAppSession();
  const pending = usePendingApprovals(store);

  return {
    run(choice, send, fail) {
      const ids = approvalsToDecline(choice, pending);

      if (ids.length === 0) {
        send();

        return;
      }

      void declineApprovals({ api, sleep }, ids).then((outcome) => {
        if (outcome.kind === "failed") {
          fail(outcome.message);

          return;
        }

        send();
      });
    },
  };
}
