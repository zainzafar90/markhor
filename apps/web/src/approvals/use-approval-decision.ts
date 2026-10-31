import { useCallback, useEffect, useRef, useState } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { Decision } from "../contract/run/approval-contract.ts";
import { haptic } from "../shell/haptic.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import type { LocalDecision } from "./approval-card-state.ts";
import { sendApprovalDecision, type DecisionOutcome } from "./approval-decision.ts";

const sleep = (ms: number): Promise<void> => new Promise((resolve) => setTimeout(resolve, ms));

function isStillPending(store: TranscriptStore, blockId: string): boolean {
  const block = store.blocks.get(blockId);

  return block?.kind === "approval" && block.status === "pending";
}

export function useApprovalDecision(
  store: TranscriptStore,
  blockId: string,
  approvalId: string,
): { local: LocalDecision; decide(decision: Decision): void } {
  const { api, reportUnauthorized } = useAppSession();
  const [local, setLocal] = useState<LocalDecision>({ kind: "idle" });
  const mounted = useRef(true);

  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
    };
  }, []);

  const settle = useCallback(
    (outcome: DecisionOutcome): void => {
      if (outcome.kind === "failed" && outcome.code === "unauthorized") {
        reportUnauthorized();
      }

      if (outcome.kind === "conflict" && isStillPending(store, blockId)) {
        void store.load();
      }

      if (!mounted.current) {
        return;
      }

      if (outcome.kind === "decided") {
        setLocal({ kind: "decided", status: outcome.status });
      } else if (outcome.kind === "conflict") {
        setLocal({ kind: "checking" });
      } else {
        setLocal({ kind: "failed", message: outcome.message });
      }
    },
    [blockId, reportUnauthorized, store],
  );

  const decide = useCallback(
    (decision: Decision): void => {
      if (decision === "allow") {
        haptic("approve");
      }

      setLocal({ kind: "sending", decision });
      void sendApprovalDecision({ api, sleep }, approvalId, decision).then(settle);
    },
    [api, approvalId, settle],
  );

  return { local, decide };
}
