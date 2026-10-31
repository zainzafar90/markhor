import { useQueryClient } from "@tanstack/react-query";
import { useRef, useState } from "react";

import { useAppSession } from "../../app/app-context.tsx";
import type { PrWrite } from "../../contract/git/pull-request-write-contract.ts";
import { prDraftsKey } from "../../environments/env-query-keys.ts";
import { refreshDetail } from "../pane/pr-queries.ts";
import { usePrScope } from "../pane/pr-scope.ts";
import { writeFailure, type WriteFailure } from "./pr-write-copy.ts";
import { prWriteAllowed } from "./pr-write-allowed.ts";

export type PrWriteState = { kind: "idle" } | { kind: "sending" } | { kind: "done" } | WriteFailure;

export type PrWriter = {
  state: PrWriteState;
  /* true when host took it; never retries itself */
  send(write: PrWrite, head: string, draftRevision?: number | null): Promise<boolean>;
  reset(): void;
};

/* one write per form; lock holds until reply */
export function usePrWriter(): PrWriter {
  const { projectId, number, envLabel, online } = usePrScope();
  const session = useAppSession();
  const client = useQueryClient();
  const [state, setState] = useState<PrWriteState>({ kind: "idle" });
  const busy = useRef(false);

  async function send(
    write: PrWrite,
    head: string,
    draftRevision: number | null = null,
  ): Promise<boolean> {
    if (!prWriteAllowed(online, busy.current)) {
      return false;
    }

    busy.current = true;
    setState({ kind: "sending" });

    try {
      const result = await session.api.writePr(projectId, {
        number,
        head,
        write,
        ...(draftRevision !== null && { draft_revision: draftRevision }),
      });

      if (result.kind !== "ok") {
        if (result.kind === "rejected" && result.status === 401) {
          session.reportUnauthorized();
        }

        setState(writeFailure(result, { envLabel }));

        return false;
      }

      setState({ kind: "done" });
      await refreshDetail(session, client, projectId, number);
      await client.invalidateQueries({
        queryKey: prDraftsKey(session.environment.key, projectId, number),
      });

      return true;
    } finally {
      busy.current = false;
    }
  }

  return { state, send, reset: () => setState({ kind: "idle" }) };
}
