import { useEffect, useMemo, useState } from "react";

import type { ShareExport } from "../contract/share-contract.ts";
import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import { workspaceErrorCopy } from "../errors/workspace-error-copy.ts";
import { buildRequest, utcOffsetMinutes, type ShareOptions } from "./share-options.ts";

export type ShareView =
  | { kind: "loading"; last: ShareExport | null }
  | { kind: "ready"; result: ShareExport }
  | { kind: "failed"; message: string };

export type FullExport = { kind: "ok"; result: ShareExport } | { kind: "failed"; message: string };

type Settled = { key: string; outcome: Exclude<ShareView, { kind: "loading" }> };

const NOT_PAIRED = "That server is no longer paired.";

/* the answer for these options, else the last one while the next loads */
function viewOf(settled: Settled | null, key: string): ShareView {
  if (settled?.key === key) {
    return settled.outcome;
  }

  return {
    kind: "loading",
    last: settled?.outcome.kind === "ready" ? settled.outcome.result : null,
  };
}

/* the preview follows the options; the whole export is fetched on demand */
export function useShareExport(
  envKey: string,
  conversationId: string,
  options: ShareOptions,
): { view: ShareView; fetchFull(): Promise<FullExport> } {
  const environments = useEnvironments();
  const session = sessionFor(environments, envKey);
  const [offset] = useState(() => utcOffsetMinutes());
  const [settled, setSettled] = useState<Settled | null>(null);
  const label = session?.environment.label ?? "that server";
  const preview = useMemo(() => buildRequest(options, offset, true), [options, offset]);
  const key = useMemo(() => JSON.stringify(preview), [preview]);

  useEffect(() => {
    if (!session) {
      return undefined;
    }

    const controller = new AbortController();

    void session.api.exportChat(conversationId, preview, controller.signal).then((reply) => {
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
  }, [session, conversationId, preview, key, label]);

  const view: ShareView = session ? viewOf(settled, key) : { kind: "failed", message: NOT_PAIRED };

  async function fetchFull(): Promise<FullExport> {
    if (view.kind === "ready" && view.result.shown_turns === view.result.turns) {
      return { kind: "ok", result: view.result };
    }

    if (!session) {
      return { kind: "failed", message: NOT_PAIRED };
    }

    const reply = await session.api.exportChat(
      conversationId,
      buildRequest(options, offset, false),
    );

    return reply.kind === "ok"
      ? { kind: "ok", result: reply.value }
      : { kind: "failed", message: workspaceErrorCopy(reply, { envLabel: label }) };
  }

  return { view, fetchFull };
}
