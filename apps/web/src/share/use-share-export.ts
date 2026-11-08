import { useEffect, useMemo, useState } from "react";

import type { ShareExport } from "../contract/transfer/share-contract.ts";
import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import { workspaceErrorCopy } from "../errors/workspace-error-copy.ts";
import {
  rangeProblem,
  reviewRequest,
  utcOffsetMinutes,
  type ShareOptions,
} from "./share-options.ts";

export type ShareView =
  | { kind: "loading"; last: ShareExport | null }
  | { kind: "ready"; result: ShareExport }
  | { kind: "failed"; message: string };

type Settled = { key: string; outcome: Exclude<ShareView, { kind: "loading" }> };

const NOT_PAIRED = "That server is no longer paired.";

function viewOf(settled: Settled | null, key: string): ShareView {
  if (settled?.key === key) {
    return settled.outcome;
  }

  return {
    kind: "loading",
    last: settled?.outcome.kind === "ready" ? settled.outcome.result : null,
  };
}

function viewFor(paired: boolean, problem: string | null, settled: ShareView): ShareView {
  if (!paired) {
    return { kind: "failed", message: NOT_PAIRED };
  }

  return problem === null ? settled : { kind: "failed", message: problem };
}

/* one whole export per option set */
export function useShareExport(
  envKey: string,
  conversationId: string,
  options: ShareOptions,
): ShareView {
  const environments = useEnvironments();
  const session = sessionFor(environments, envKey);
  const [offset] = useState(() => utcOffsetMinutes());
  const [settled, setSettled] = useState<Settled | null>(null);
  const label = session?.environment.label ?? "that server";
  const request = useMemo(() => reviewRequest(options, offset), [options, offset]);
  const key = useMemo(() => JSON.stringify(request), [request]);
  const problem = rangeProblem(options.range);

  useEffect(() => {
    if (!session || problem !== null) {
      return undefined;
    }

    const controller = new AbortController();

    void session.api.exportChat(conversationId, request, controller.signal).then((reply) => {
      if (controller.signal.aborted) {
        return;
      }

      const outcome: Settled["outcome"] =
        reply.kind === "ok"
          ? { kind: "ready", result: reply.value }
          : { kind: "failed", message: workspaceErrorCopy(reply, { envLabel: label }) };

      setSettled({ key, outcome });
    });

    return () => controller.abort();
  }, [session, problem, conversationId, request, key, label]);

  return viewFor(session !== null, problem, viewOf(settled, key));
}
