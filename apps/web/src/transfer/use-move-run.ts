import { useCallback, useEffect, useRef, useState } from "react";

import type { ApiResult } from "../api/api-result.ts";
import { uuidV7 } from "../api/uuid-v7.ts";
import type {
  PreviewTransferRequest,
  TransferView,
} from "../contract/transfer/transfer-contract.ts";
import type { TransferApi } from "./transfer-api.ts";
import { useLatest } from "../ui/use-latest.ts";
import { POLL_MS, pollStep } from "./transfer-poll.ts";
import { isSettled } from "./transfer-progress.ts";
import { failureText, startOutcome } from "./transfer-start-outcome.ts";

export type RunState =
  | { kind: "idle" }
  /* reading a move already running on hub */
  | { kind: "loading" }
  | { kind: "starting" }
  | { kind: "failed"; message: string }
  | { kind: "tracking"; view: TransferView; problem: string | null };

type MoveRun = {
  run: RunState;
  start(request: PreviewTransferRequest): void;
  cancel(): void;
  /* resumed move the hub could not read */
  reread(): void;
  undoResumed(): void;
  reset(): void;
};

/* move runs on hub; this starts and watches */
export function useMoveRun(input: {
  hub: TransferApi;
  resume: string | null;
  onView(view: TransferView): void;
}): MoveRun {
  const { hub, resume } = input;
  const [run, setRun] = useState<RunState>(
    resume === null ? { kind: "idle" } : { kind: "loading" },
  );
  const transferId = useRef<string | null>(null);
  const lastResolveAt = useRef<number | null>(null);
  const inFlight = useRef(false);
  const onView = useRef(input.onView);
  const tracked = run.kind === "tracking" ? run.view : null;
  const latestView = useLatest(tracked);
  const pollId = tracked !== null && !isSettled(tracked) ? tracked.transfer_id : null;

  useEffect(() => {
    onView.current = input.onView;
  });

  const accept = useCallback((result: ApiResult<TransferView>) => {
    if (result.kind === "ok") {
      setRun({ kind: "tracking", view: result.value, problem: null });
      onView.current(result.value);
      return;
    }

    setRun((now) =>
      now.kind === "tracking" ? { ...now, problem: failureText(result) } : { kind: "idle" },
    );
  }, []);

  const settleRead = useCallback(
    (result: ApiResult<TransferView>) => {
      if (result.kind === "ok") {
        accept(result);
        return;
      }

      setRun({ kind: "failed", message: failureText(result) });
    },
    [accept],
  );

  useEffect(() => {
    if (resume === null) {
      return;
    }

    void hub.getMove(resume).then(settleRead);
  }, [hub, resume, settleRead]);

  const reread = useCallback(() => {
    if (resume !== null) {
      setRun({ kind: "loading" });
      void hub.resolveMove(resume).then(settleRead);
    }
  }, [hub, resume, settleRead]);

  const undoResumed = useCallback(() => {
    if (resume !== null) {
      setRun({ kind: "loading" });
      void hub.cancelMove(resume).then(settleRead);
    }
  }, [hub, resume, settleRead]);

  useEffect(() => {
    if (pollId === null) {
      return;
    }

    const timer = window.setInterval(() => {
      const view = latestView.current;

      if (view === null) {
        return;
      }

      const step = pollStep({ view, now: Date.now(), lastResolveAt: lastResolveAt.current });

      if (inFlight.current || step === "stop") {
        return;
      }

      inFlight.current = true;
      lastResolveAt.current = step === "resolve" ? Date.now() : lastResolveAt.current;

      const asked = step === "resolve" ? hub.resolveMove(pollId) : hub.getMove(pollId);

      void asked.then((result) => {
        inFlight.current = false;
        accept(result);
      });
    }, POLL_MS);

    return () => window.clearInterval(timer);
  }, [hub, pollId, latestView, accept]);

  const start = useCallback(
    (request: PreviewTransferRequest) => {
      const id = transferId.current ?? uuidV7();

      transferId.current = id;
      setRun({ kind: "starting" });
      void hub.startMove({ transfer_id: id, ...request }).then((result) => {
        const outcome = startOutcome(result);

        if (outcome.kind === "tracking") {
          accept({ kind: "ok", status: 200, value: outcome.view });
          return;
        }

        transferId.current = outcome.keepId ? id : null;
        setRun({ kind: "failed", message: outcome.message });
      });
    },
    [hub, accept],
  );

  const cancel = useCallback(() => {
    if (tracked !== null) {
      void hub.cancelMove(tracked.transfer_id).then(accept);
    }
  }, [hub, tracked, accept]);

  const reset = useCallback(() => {
    transferId.current = null;
    lastResolveAt.current = null;
    setRun({ kind: "idle" });
  }, []);

  return { run, start, cancel, reread, undoResumed, reset };
}
